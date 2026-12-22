---------------------------- MODULE ShownScreen ----------------------------
(***************************************************************************)
(* BB acts on a digit only on the screen its sender was shown.             *)
(*                                                                         *)
(* Each action is one indivisible step of the code it names: one SQLite    *)
(* write, one event the bot reads, or one step outside BB. The rule is in  *)
(* docs/spec/menu.md, under Restart. SKILL.md says what is left out.       *)
(***************************************************************************)
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANTS
    MaxMessages,    \* how many messages the P1s send
    MaxSends,       \* how many sends BB queues
    MaxStops,       \* how many times BB stops
    MaxEnds,        \* how many sales P2 ends, or expire
    Lag,            \* TRUE: a message takes time between a P1's phone and signal-cli
    Broken          \* "nothing", or the one part of the code that is broken

VARIABLES
    \* The SQLite file. It survives a stop.
    screen,         \* table `screen`, as the kind of screen
    awaiting,       \* table `awaiting_screen`: the send that shows that screen, 0 for no row
    outbound,       \* table `outbound`, in the order of its ids
    lastId,         \* the AUTOINCREMENT counter of `outbound`
    inbox,          \* table `inbox`
    openSale,       \* that P1's open sale in `lot_event`: "no", "unpaid", or "paid" once marked I've paid
    active,         \* the P1s table `p1` holds as not deactivated
    \* The bot's memory, gone after a stop.
    running,
    inFlight,       \* `in_flight` in bot.rs: the send signal-cli has not answered
    \* signal-cli and Signal.
    posted,         \* the send signal-cli works on
    wire,           \* what signal-cli wrote to the bot and the bot has not read
    toPhone, toP2,  \* on the way between a P1's phone and signal-cli, only with Lag
    phone,          \* the last screen that reached each P1's phone
    \* Only for the rules. The code has none of these.
    held,           \* which showing of a screen BB holds: every send that shows one has its own
    used,           \* BB has acted on the showing it holds
    lastShowing,
    act,            \* what the last step did on a digit
    typed, stops, ends

vars == <<screen, awaiting, outbound, lastId, inbox, openSale, active, running, inFlight, posted,
          wire, toPhone, toP2, phone, held, used, lastShowing, act, typed, stops,
          ends>>

P1s == {"ada", "bea"}
InOrderAdded == <<"ada", "bea">>

\* `one` is 1: it accepts an offer, and is I've paid on the pay screen. `two` is 2: it cancels the sale
\* on the pay screen. Each repeats any other screen. `back` is 0, and `wake` is `trade` or `buy`. No P1
\* here types a bitcoin address, so an address prompt opens no sale.
Texts == {"one", "two", "back", "wake"}

\* Ada is in custody mode. Bea is in self-custody, so accepting an offer asks Bea for an address.
Custody == {"ada"}

NoSend == [id |-> 0, to |-> "nobody", showing |-> 0, pays |-> FALSE, due |-> FALSE]
NoPost == [send |-> NoSend, delivered |-> FALSE, heard |-> FALSE]
NoAct == [typedOn |-> 0, held |-> 0, again |-> FALSE]

Min(S) == CHOOSE x \in S : \A y \in S : x <= y
Max(S) == CHOOSE x \in S : \A y \in S : x >= y
Without(queue, id) == SelectSeq(queue, LAMBDA send : send.id # id)
Ids(queue) == {queue[i].id : i \in 1..Len(queue)}

Init ==
    /\ screen = [p \in P1s |-> "none"]
    /\ awaiting = [p \in P1s |-> 0]
    /\ outbound = <<>>
    /\ lastId = 0
    /\ inbox = <<>>
    /\ openSale = [p \in P1s |-> "no"]
    /\ active = P1s
    /\ running = TRUE
    /\ inFlight = NoSend
    /\ posted = NoPost
    /\ wire = <<>>
    /\ toPhone = [p \in P1s |-> <<>>]
    /\ toP2 = [p \in P1s |-> <<>>]
    /\ phone = [p \in P1s |-> 0]
    /\ held = [p \in P1s |-> 0]
    /\ used = [p \in P1s |-> FALSE]
    /\ lastShowing = 0
    /\ act = NoAct
    /\ typed = 0
    /\ stops = 0
    /\ ends = 0

(***************************************************************************)
(* Outside BB                                                              *)
(***************************************************************************)

\* A P1 sends a message while looking at the last screen that reached the phone.
P1Types(p, text) ==
    LET message == [from |-> p, text |-> text, typedOn |-> phone[p]]
    IN  /\ typed < MaxMessages
        /\ typed' = typed + 1
        /\ IF Lag
           THEN toP2' = [toP2 EXCEPT ![p] = Append(@, message)] /\ UNCHANGED wire
           ELSE wire' = Append(wire, [kind |-> "message", message |-> message])
                /\ UNCHANGED toP2
        /\ act' = NoAct
        /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, inFlight, posted,
                       toPhone, phone, held, used, lastShowing, openSale, active, stops, ends>>

\* Only with Lag: signal-cli gets the next message a P1 sent.
MessageReachesSignalCli(p) ==
    /\ toP2[p] # <<>>
    /\ wire' = Append(wire, [kind |-> "message", message |-> Head(toP2[p])])
    /\ toP2' = [toP2 EXCEPT ![p] = Tail(@)]
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, inFlight, posted,
                   toPhone, phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* Only with Lag: a P1's phone gets the next screen Signal's server took.
ScreenReachesPhone(p) ==
    /\ toPhone[p] # <<>>
    /\ phone' = [phone EXCEPT ![p] = Head(toPhone[p])]
    /\ toPhone' = [toPhone EXCEPT ![p] = Tail(@)]
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, inFlight, posted, wire,
                   toP2, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* Signal's server takes the send signal-cli works on. A send that shows no screen, such as an
\* announcement, leaves the P1 looking at the same screen.
SignalTakesSend ==
    LET send == posted.send
    IN  /\ send # NoSend
        /\ ~posted.delivered
        /\ posted' = [posted EXCEPT !.delivered = TRUE]
        /\ CASE send.showing = 0 -> UNCHANGED <<phone, toPhone>>
             [] send.showing # 0 /\ Lag ->
                    toPhone' = [toPhone EXCEPT ![send.to] = Append(@, send.showing)]
                    /\ UNCHANGED phone
             [] OTHER ->
                    phone' = [phone EXCEPT ![send.to] = send.showing]
                    /\ UNCHANGED toPhone
        /\ act' = NoAct
        /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, inFlight, wire,
                       toP2, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* signal-cli writes its answer. A network failure can hide a send that reached Signal's server.
\* An answer to a bot that stopped goes nowhere.
Answers == {"accepted", "network failure", "other rejection"}

SignalCliAnswers(answer) ==
    /\ posted # NoPost
    /\ answer = "accepted" => posted.delivered
    /\ answer = "other rejection" => ~posted.delivered
    /\ wire' = IF posted.heard
               THEN Append(wire, [kind |-> "answer", answer |-> answer])
               ELSE wire
    /\ posted' = NoPost
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, inFlight, toPhone, toP2,
                   phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* Time passes, and some held sends fall due: an offer or announcement spaced 15 seconds apart,
\* or a send kept 60 seconds after a network failure.
HeldSends == {i \in 1..Len(outbound) : ~outbound[i].due}

SendsFallDue(falling) ==
    /\ falling # {}
    /\ outbound' = [i \in 1..Len(outbound) |->
                        IF i \in falling THEN [outbound[i] EXCEPT !.due = TRUE] ELSE outbound[i]]
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, lastId, inbox, running, inFlight, posted, wire, toPhone,
                   toP2, phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

ClockMoves == \E falling \in SUBSET HeldSends : SendsFallDue(falling)

(***************************************************************************)
(* BB                                                                      *)
(***************************************************************************)

\* src/adapters/sqlite/outbound.rs, `queue`, for one or more sends in one write. AUTOINCREMENT in
\* src/adapters/sqlite.rs never gives an id twice.
FirstNewId ==
    IF Broken = "outbound reuses an id"
    THEN (IF outbound = <<>> THEN 0 ELSE Max(Ids(outbound))) + 1
    ELSE lastId + 1

\* src/application/mod.rs, `open_screen`: the screen, the send that shows it, and the
\* `awaiting_screen` row that names that send, in the caller's write. `queue` is `outbound` as that
\* write left it. `pays` says the send is a pay screen, which the code reads from its body.
OpenScreen(p, kind, queue) ==
    /\ screen' = [screen EXCEPT ![p] = kind]
    /\ outbound' = Append(queue, [id |-> FirstNewId, to |-> p, showing |-> lastShowing + 1,
                                  pays |-> kind = "sale", due |-> TRUE])
    /\ awaiting' = [awaiting EXCEPT ![p] = FirstNewId]
    /\ lastId' = FirstNewId
    /\ held' = [held EXCEPT ![p] = lastShowing + 1]
    /\ used' = [used EXCEPT ![p] = FALSE]
    /\ lastShowing' = lastShowing + 1

\* src/adapters/sqlite/outbound.rs, `close_screen`: the screen goes, with the `awaiting_screen` row
\* and the send that row names, in the caller's write. `queue` is `outbound` as that write left it.
CloseScreen(p, queue) ==
    /\ screen' = [screen EXCEPT ![p] = "none"]
    /\ outbound' = Without(queue, awaiting[p])
    /\ awaiting' = [awaiting EXCEPT ![p] = 0]
    /\ held' = [held EXCEPT ![p] = 0]
    /\ used' = [used EXCEPT ![p] = FALSE]

\* src/application/sale.rs, `end`: the pay screens that a cancel, a confirmation, or a sale expiry
\* removes from `outbound`, in its own write.
WithoutPayScreens(p) ==
    IF Broken = "a sale that ends leaves a pay screen queued"
    THEN outbound
    ELSE SelectSeq(outbound, LAMBDA send : ~(send.to = p /\ send.pays))

\* src/application/mod.rs, `Bb::answer_read` with `menu::answer` in src/application/menu.rs: one
\* message, answered in one write (ADR-0075).
AnswersOldestMessage ==
    /\ running
    /\ inbox # <<>>
    /\ LET message == Head(inbox)
           p == message.from
           skipping == awaiting[p] # 0 /\ Broken # "BB skips nothing"
           woken == CASE skipping /\ screen[p] # "none" -> screen[p]
                      [] ~skipping /\ openSale[p] = "unpaid" -> "sale"
                      [] ~skipping /\ openSale[p] = "paid" -> "paid"
                      [] OTHER -> "menu"
           after == CASE screen[p] = "offer" /\ message.text = "one" ->
                             IF p \in Custody THEN "sale" ELSE "prompt"
                      [] screen[p] = "prompt" /\ message.text = "back" -> "offer"
                      [] screen[p] = "sale" /\ message.text = "one" -> "paid"
                      [] screen[p] = "sale" /\ message.text = "two" -> "none"
                      \* The pay screen has no Back, before I've paid or after it.
                      [] screen[p] \in {"menu", "offer"} /\ message.text = "back" -> "none"
                      [] OTHER -> screen[p]
           \* src/application/sale.rs, `accept_offer`, `mark_paid`, and `cancel_own_sale`, in the
           \* write that shows the screen after it.
           sale == [openSale EXCEPT ![p] =
                        CASE screen[p] = "offer" /\ after = "sale" -> "unpaid"
                          [] screen[p] = "sale" /\ after = "paid" -> "paid"
                          [] screen[p] = "sale" /\ after = "none" -> "no"
                          [] OTHER -> @]
           queue == IF sale[p] # openSale[p] /\ sale[p] = "no"
                    THEN WithoutPayScreens(p)
                    ELSE outbound
           acts == [typedOn |-> message.typedOn, held |-> held[p], again |-> used[p]]
       IN  CASE message.text = "wake" ->
                    /\ OpenScreen(p, woken, outbound)
                    /\ inbox' = Tail(inbox)
                    /\ act' = NoAct
                    /\ UNCHANGED <<openSale, running, inFlight, stops, ends>>
             [] message.text # "wake" /\ (skipping \/ screen[p] = "none") ->
                    /\ inbox' = Tail(inbox)
                    /\ act' = NoAct
                    /\ UNCHANGED <<screen, outbound, awaiting, lastId, held, used, lastShowing,
                                   openSale, running, inFlight, stops, ends>>
             [] OTHER ->
                    \/ /\ OpenScreen(p, after, queue)
                       /\ inbox' = Tail(inbox)
                       /\ act' = acts
                       /\ openSale' = sale
                       /\ UNCHANGED <<running, inFlight, stops, ends>>
                    \* What the message did commits first, and BB stops before the second write.
                    \/ /\ Broken = "the screen has its own write"
                       /\ stops < MaxStops
                       /\ stops' = stops + 1
                       /\ running' = FALSE
                       /\ inFlight' = NoSend
                       /\ used' = [used EXCEPT ![p] = TRUE]
                       /\ act' = acts
                       /\ openSale' = sale
                       /\ UNCHANGED <<screen, outbound, awaiting, lastId, held, lastShowing,
                                      inbox, ends>>
    /\ UNCHANGED <<posted, wire, toPhone, toP2, phone, active, typed>>

\* src/application/outbound.rs, `release`: the oldest due send that no send before it to the same
\* recipient holds back. src/bot.rs posts it, and posts no other until it has the answer.
Releasable ==
    {i \in 1..Len(outbound) :
        /\ outbound[i].due
        /\ \/ Broken = "a kept send holds back no other"
           \/ \A j \in 1..(i - 1) : outbound[j].to # outbound[i].to}

ReleasesSend ==
    /\ running
    /\ inbox = <<>>
    /\ inFlight = NoSend
    /\ posted = NoPost
    /\ Releasable # {}
    /\ inFlight' = outbound[Min(Releasable)]
    /\ posted' = [send |-> outbound[Min(Releasable)], delivered |-> FALSE, heard |-> TRUE]
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, running, wire, toPhone, toP2,
                   phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* src/application/mod.rs, `Bb::receive`: the message is stored in a write of its own, before
\* `AnswersOldestMessage`. A message from a deactivated P1 is not stored, and gets no reply.
ReadsMessage ==
    /\ running
    /\ inbox = <<>>
    /\ wire # <<>>
    /\ Head(wire).kind = "message"
    /\ inbox' = IF Head(wire).message.from \in active THEN <<Head(wire).message>> ELSE <<>>
    /\ wire' = Tail(wire)
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, running, inFlight, posted, toPhone, toP2,
                   phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* src/application/mod.rs, `Bb::answered`, one write per answer.
ReadsAnswer(answer) ==
    LET send == inFlight
        named == {p \in P1s : awaiting[p] = send.id}
        dropsOffer == named # {} /\ screen[send.to] = "offer"
        notAwaiting(ps) == [p \in P1s |-> IF p \in ps THEN 0 ELSE awaiting[p]]
    IN  /\ running
        /\ inbox = <<>>
        /\ wire # <<>>
        /\ Head(wire).kind = "answer"
        /\ Head(wire).answer = answer
        /\ wire' = Tail(wire)
        /\ inFlight' = NoSend
        /\ CASE answer = "accepted" ->
                    \* `dequeue`, then `stop_awaiting` by the send's id.
                    /\ outbound' = Without(outbound, send.id)
                    /\ awaiting' = notAwaiting(IF Broken = "any accepted send shows the screen"
                                               THEN {send.to} ELSE named)
                    /\ UNCHANGED <<screen, held, used>>
             [] answer = "network failure" ->
                    \* `hold_until`.
                    /\ outbound' = [i \in 1..Len(outbound) |->
                                        IF outbound[i].id = send.id
                                        THEN [outbound[i] EXCEPT !.due = FALSE]
                                        ELSE outbound[i]]
                    /\ UNCHANGED <<screen, awaiting, held, used>>
             [] answer = "other rejection" /\ dropsOffer ->
                    \* `dequeue`, then `menu::drop_offer`. An offer's address prompt stays.
                    CloseScreen(send.to, Without(outbound, send.id))
             [] OTHER ->
                    /\ outbound' = Without(outbound, send.id)
                    /\ awaiting' = notAwaiting(IF Broken = "a rejected send shows the screen"
                                               THEN named ELSE {})
                    /\ UNCHANGED <<screen, held, used>>
        /\ act' = NoAct
        /\ UNCHANGED <<lastId, inbox, running, posted, toPhone, toP2, phone, lastShowing, openSale,
                       active, typed, stops, ends>>

\* src/application/mod.rs, `send_offers`: P2 records an offered lot, and each P1 who is not
\* deactivated and has no open sale gets an offer in that write, the first at once and the next 15
\* seconds later.
SendsOffers ==
    LET gets(p) == p \in active /\ openSale[p] = "no"
        offered == SelectSeq(InOrderAdded, gets)
        place(p) == CHOOSE i \in 1..Len(offered) : offered[i] = p
    IN  /\ running
        /\ inbox = <<>>
        /\ offered # <<>>
        /\ screen' = [p \in P1s |-> IF gets(p) THEN "offer" ELSE screen[p]]
        /\ outbound' = outbound \o [i \in 1..Len(offered) |->
                            [id |-> FirstNewId + i - 1, to |-> offered[i],
                             showing |-> lastShowing + i, pays |-> FALSE, due |-> i = 1]]
        /\ awaiting' = [p \in P1s |-> IF gets(p) THEN FirstNewId + place(p) - 1
                                      ELSE awaiting[p]]
        /\ lastId' = FirstNewId + Len(offered) - 1
        /\ held' = [p \in P1s |-> IF gets(p) THEN lastShowing + place(p) ELSE held[p]]
        /\ used' = [p \in P1s |-> ~gets(p) /\ used[p]]
        /\ lastShowing' = lastShowing + Len(offered)
        /\ act' = NoAct
        /\ UNCHANGED <<inbox, running, inFlight, posted, wire, toPhone, toP2, phone, openSale,
                       active, typed, stops, ends>>

\* src/application/sale.rs, `open_sale`: a P1 has one open sale at most, and a sale that opens
\* drops the offer BB holds for that P1, also while signal-cli has that offer's send.
OpensSale(p) ==
    /\ running
    /\ inbox = <<>>
    /\ p \in active
    /\ openSale[p] = "no"
    /\ openSale' = [openSale EXCEPT ![p] = "unpaid"]
    /\ IF screen[p] \in {"offer", "prompt"}
       THEN CloseScreen(p, outbound)
       ELSE UNCHANGED <<screen, outbound, awaiting, held, used>>
    /\ act' = NoAct
    /\ UNCHANGED <<lastId, inbox, running, inFlight, posted, wire, toPhone, toP2, phone,
                   lastShowing, active, typed, stops, ends>>

\* src/application/sale.rs, `cancel_sale` and `confirm_fiat`: P2 cancels a P1's open sale or confirms its
\* fiat, before or after I've paid. Its pay screens still queued go, and that P1 gets a message that
\* leaves them no screen.
P2EndsSale(p) ==
    /\ running
    /\ inbox = <<>>
    /\ ends < MaxEnds
    /\ ends' = ends + 1
    /\ openSale[p] # "no"
    /\ openSale' = [openSale EXCEPT ![p] = "no"]
    /\ OpenScreen(p, "none", WithoutPayScreens(p))
    /\ act' = NoAct
    /\ UNCHANGED <<inbox, running, inFlight, posted, wire, toPhone, toP2, phone, active, typed,
                   stops>>

\* src/application/sale.rs, `expire`, for each sale `Bb::sale_expiry_due` finds due: a sale not marked
\* I've paid ends, its pay screens still queued go, and that P1 gets a message above the P1 main menu.
\* bot.rs runs it only with no message read and not answered. One write can end a sale of each P1, as
\* two of these steps do with no step between them.
ExpiresSale(p) ==
    /\ running
    /\ inbox = <<>>
    /\ ends < MaxEnds
    /\ ends' = ends + 1
    /\ openSale[p] = "unpaid"
    /\ openSale' = [openSale EXCEPT ![p] = "no"]
    /\ OpenScreen(p, "menu", IF Broken = "an expired sale leaves a pay screen queued"
                             THEN outbound ELSE WithoutPayScreens(p))
    /\ act' = NoAct
    /\ UNCHANGED <<inbox, running, inFlight, posted, wire, toPhone, toP2, phone, active, typed,
                   stops>>

\* src/application/mod.rs, `deactivate_p1`: a P1 with no open sale. The screen goes, with every send
\* queued to that P1. A send signal-cli already has can still arrive.
Deactivates(p) ==
    /\ running
    /\ inbox = <<>>
    /\ p \in active
    /\ openSale[p] = "no"
    /\ active' = active \ {p}
    /\ CloseScreen(p, SelectSeq(outbound, LAMBDA send : send.to # p))
    /\ act' = NoAct
    /\ UNCHANGED <<lastId, inbox, openSale, running, inFlight, posted, wire, toPhone, toP2, phone,
                   lastShowing, typed, stops, ends>>

\* src/application/mod.rs, `announce`: a send to each P1 who is not deactivated. It shows no screen.
Announces ==
    LET recipients == SelectSeq(InOrderAdded, LAMBDA p : p \in active)
    IN  /\ running
        /\ inbox = <<>>
        /\ recipients # <<>>
        /\ outbound' = outbound \o [i \in 1..Len(recipients) |->
                            [id |-> FirstNewId + i - 1, to |-> recipients[i],
                             showing |-> 0, pays |-> FALSE, due |-> i = 1]]
        /\ lastId' = FirstNewId + Len(recipients) - 1
        /\ act' = NoAct
        /\ UNCHANGED <<screen, awaiting, inbox, running, inFlight, posted, wire, toPhone, toP2,
                       phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

\* Android stops BB between any two steps. Answers the bot had not read are gone. Messages it had
\* not read are gone with the connection, or still wait at Signal.
Stops(keepsMessages) ==
    /\ running
    /\ stops < MaxStops
    /\ stops' = stops + 1
    /\ running' = FALSE
    /\ inFlight' = NoSend
    /\ posted' = [posted EXCEPT !.heard = FALSE]
    /\ wire' = IF keepsMessages
               THEN SelectSeq(wire, LAMBDA event : event.kind = "message")
               ELSE <<>>
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, toPhone, toP2, phone, held, used,
                   lastShowing, openSale, active, typed, ends>>

\* The bot starts again and answers what it had read first: `inbox` blocks every other step of BB.
\* signal-cli is done with the send it had before the stop.
Starts ==
    /\ ~running
    /\ posted = NoPost
    /\ running' = TRUE
    /\ act' = NoAct
    /\ UNCHANGED <<screen, awaiting, outbound, lastId, inbox, inFlight, posted, wire, toPhone,
                   toP2, phone, held, used, lastShowing, openSale, active, typed, stops, ends>>

Next ==
    \/ \E p \in P1s, text \in Texts : P1Types(p, text)
    \/ \E p \in P1s : MessageReachesSignalCli(p)
    \/ \E p \in P1s : ScreenReachesPhone(p)
    \/ SignalTakesSend
    \/ \E answer \in Answers : SignalCliAnswers(answer)
    \/ ClockMoves
    \/ AnswersOldestMessage
    \/ ReleasesSend
    \/ ReadsMessage
    \/ \E answer \in Answers : ReadsAnswer(answer)
    \/ SendsOffers
    \/ \E p \in P1s : OpensSale(p)
    \/ \E p \in P1s : P2EndsSale(p)
    \/ \E p \in P1s : ExpiresSale(p)
    \/ \E p \in P1s : Deactivates(p)
    \/ Announces
    \/ \E keepsMessages \in BOOLEAN : Stops(keepsMessages)
    \/ Starts

Spec == Init /\ [][Next]_vars

\* A sale that P2 ends, or that expires, counts as one more send than it queues. Without that, TLC takes
\* 10 minutes, not 3.
Bounded == lastId + ends <= MaxSends

(***************************************************************************)
(* The rules                                                               *)
(***************************************************************************)

\* A digit acts only on the screen its sender was looking at when they typed it.
DigitActsOnTheShownScreen == act.typedOn = act.held

\* A screen BB sent once takes one digit, so a repeated `1` never acts twice.
AScreenActsOnce == ~act.again

\* BB sends no pay screen once its sale has ended (docs/spec/messaging.md).
NoPayScreenOfAnEndedSale ==
    \A i \in 1..Len(outbound) : outbound[i].pays => openSale[outbound[i].to] # "no"

=============================================================================
