------------------------------ MODULE Traces ------------------------------
(***************************************************************************)
(* Random runs of ShownScreen, one per printed line, for replay/ to step   *)
(* the real `Bb` through. Each step is `label|state after it`.             *)
(***************************************************************************)
EXTENDS ShownScreen

CONSTANT Depth

VARIABLE log

Table(p) == screen'[p] \o ":" \o ToString(awaiting'[p])

RECURSIVE Queue(_)
Queue(queue) ==
    IF queue = <<>> THEN ""
    ELSE "/" \o ToString(Head(queue).id) \o ":" \o Head(queue).to \o ":"
             \o (IF Head(queue).due THEN "due" ELSE "held") \o Queue(Tail(queue))

\* The send BB releases when bot.rs asks, or 0 while it waits.
NextSend ==
    IF ~running THEN "stopped"
    ELSE ToString(IF Releasable = {} THEN 0 ELSE outbound[Min(Releasable)].id)

Log(label) ==
    log' = log \o ";" \o label \o "|" \o Table("ada") \o " " \o Table("bea")
               \o " " \o Queue(outbound') \o " " \o ToString(Len(inbox')) \o " " \o NextSend'

\* The queues stay short, few answers are rejections, and no sale opens early, since that P1 then
\* gets no offer. So a run reaches many digits that act.
Rarely == typed % 4 = 0

\* BB takes a digit from this P1. Fewer digits that it skips are typed, so that more digits act.
Shown(p) == screen[p] # "none" /\ awaiting[p] = 0

TraceNext ==
    \/ \E p \in P1s : typed > 12 /\ typed % 12 = 5 /\ OpensSale(p) /\ Log("sale " \o p)
    \/ \E p \in P1s, how \in {"p2-cancel ", "confirm-fiat "} :
            typed > 12 /\ typed % 12 = 9 /\ P2EndsSale(p) /\ Log(how \o p)
    \* The replay's clock passes the 24 hours of every open sale, so the other P1 has none it would end.
    \/ \E p \in P1s :
            /\ typed > 12 /\ typed % 12 \in {1, 3, 11}
            /\ \A other \in P1s \ {p} : openSale[other] # "unpaid"
            /\ ExpiresSale(p)
            /\ Log("expire " \o p)
    \/ \E p \in P1s : typed > 12 /\ typed % 12 = 7 /\ Deactivates(p) /\ Log("deactivate " \o p)
    \/ \E p \in P1s, text \in Texts :
            /\ Len(wire) < 2
            /\ text = "wake" => Len(outbound) < 2 /\ (screen[p] = "sale" => Rarely)
            /\ ~(text # "wake" /\ ~Shown(p) /\ typed % 4 = 2)
            /\ P1Types(p, text)
            /\ UNCHANGED log
    \/ SignalTakesSend /\ UNCHANGED log
    \/ \E answer \in Answers :
            /\ answer # "accepted" => Rarely
            /\ SignalCliAnswers(answer)
            /\ UNCHANGED log
    \/ SendsFallDue(HeldSends) /\ Log("clock")
    \/ AnswersOldestMessage /\ Log(CASE act' = NoAct -> "answer"
                                    [] openSale' = openSale -> "act"
                                    [] \E p \in P1s : openSale[p] = "no" /\ openSale'[p] # "no" -> "accept"
                                    [] \E p \in P1s : openSale[p] # "no" /\ openSale'[p] = "no" -> "cancel"
                                    [] OTHER -> "ive-paid")
    \/ ReleasesSend /\ Log("release " \o ToString(inFlight'.id) \o " " \o inFlight'.to)
    \/ LET message == Head(wire).message
       IN  ReadsMessage /\ Log((IF inbox' = <<>> THEN "ignore " ELSE "read ")
                                   \o message.from \o " " \o message.text)
    \/ \E answer \in Answers : ReadsAnswer(answer) /\ Log(answer)
    \/ Len(outbound) < 2 /\ SendsOffers /\ Log("offers")
    \/ Len(outbound) < 2 /\ Announces /\ Log("announce")
    \/ \E keepsMessages \in BOOLEAN : Rarely /\ Stops(keepsMessages) /\ Log("stop")
    \/ Starts /\ Log("start")

TraceSpec == Init /\ log = "" /\ [][TraceNext]_<<vars, log>>

Emit == TLCGet("level") < Depth \/ PrintT("TRACE" \o log)

=============================================================================
