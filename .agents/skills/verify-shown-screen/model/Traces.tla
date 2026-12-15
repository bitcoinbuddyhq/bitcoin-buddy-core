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

Log(label) ==
    log' = log \o ";" \o label \o "|" \o Table("ada") \o " " \o Table("bea")
               \o " " \o Queue(outbound') \o " " \o ToString(Len(inbox'))

\* The queues stay short and few answers are rejections, so a run reaches many digits that act.
Rarely == typed % 4 = 0

\* A sale is a run's last step: with a sale open, `trade` shows the sale, which ShownScreen leaves
\* out, and the code sends that P1 no offer. In an action, TLC's level is that of the state after it.
LastStep == TLCGet("level") = Depth

TraceNext ==
    \/ \E p \in P1s : LastStep /\ OpensSale(p) /\ Log("sale " \o p)
    \/ \E p \in P1s, text \in Texts :
            /\ Len(wire) < 2
            /\ text = "wake" => Len(outbound) < 2
            /\ P1Types(p, text)
            /\ UNCHANGED log
    \/ SignalTakesSend /\ UNCHANGED log
    \/ \E answer \in Answers :
            /\ answer # "accepted" => Rarely
            /\ SignalCliAnswers(answer)
            /\ UNCHANGED log
    \/ SendsFallDue(HeldSends) /\ Log("clock")
    \/ AnswersOldestMessage /\ Log(IF act' = NoAct THEN "answer" ELSE "act")
    \/ ReleasesSend /\ Log("release " \o ToString(inFlight'.id) \o " " \o inFlight'.to)
    \/ ReadsMessage /\ Log("read " \o inbox'[1].from \o " " \o inbox'[1].text)
    \/ \E answer \in Answers : ReadsAnswer(answer) /\ Log(answer)
    \/ Len(outbound) < 2 /\ SendsOffers /\ Log("offers")
    \/ Len(outbound) < 2 /\ Announces /\ Log("announce")
    \/ \E keepsMessages \in BOOLEAN : Rarely /\ Stops(keepsMessages) /\ Log("stop")
    \/ Starts /\ Log("start")

TraceSpec == Init /\ log = "" /\ [][TraceNext]_<<vars, log>>

Emit == TLCGet("level") < Depth \/ PrintT("TRACE" \o log)

=============================================================================
