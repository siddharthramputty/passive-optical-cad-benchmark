# HR and expert-agent staffing

The recruiting coordinator owns role definitions, screening, and assignment
records for the passive optical CAD benchmark. The project lead approves
assignments, reviews evidence, and decides which claims may ship.

## Recruiting workflow

1. Open a bounded GitHub issue with an obligation ID, required expertise,
   allowed inputs, exclusive deliverable, checkpoint, and reviewer.
2. Give candidates a short work sample with an independently checkable answer.
   Record the task, candidate identity, actual execution route, revision,
   result, and any limitations.
3. Assign an agent when its sample meets the issue criteria. Record the exact
   agent handle, source revision, ownership, time limit, and output location.
   Resolve overlapping ownership before work starts.
4. Review the returned artifact, reproduce its checks, and record whether it
   was accepted. Keep unresolved issues and failed screens visible.
5. Route physical metrology and independent release sign-off to qualified
   humans who can perform those checks directly.

## Expert-agent roles

| Role | Screening work sample | First assignment |
| --- | --- | --- |
| Applied mathematics and Rattle | Trace one theorem's assumptions to concrete parameter checks and supply a boundary counterexample if a premise is removed. | Review O1 and O2 and record correspondence gaps between Rust and AnTT. |
| Computational geometry | Identify a disconnected mesh or a vertex with a disconnected link despite plausible edge counts. | Review O3 against the indexed OBJ exports. |
| CAD benchmarking | Rebuild a frozen fixture case and return the saved editable solid with the exact tool version and inspection results. | Execute the FreeCAD comparison in the published protocol. |
| Reproducibility and release | Replay one published artifact from a clean checkout and record the commands and hashes. | Assemble the reproducible benchmark release and check the audit links. |
| Metrology planning | Review the proposed measurements, instrument uncertainty and acceptance calculation. | Prepare the O6 worksheet for a human operator to record actual measurements. |

An agent may draft, implement, or review work within its assigned issue. An
agent's role label does not establish academic credentials or professional
licensure. Human physical measurements and independent release review require
the actual participant's evidence. Paid engagements require a named hiring
authority, an approved budget, and written terms.
