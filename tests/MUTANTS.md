# Deliberate bugs

Each line is one bug put into the translator by `tools/mutants.py`, and how many random programs `seqtest` ran until it noticed (at most 100,000).
Run [51814684418](https://github.com/yafi-s/transplant/actions/runs/51814684418) of commit cd01576, Run [51817248351](https://github.com/yafi-s/transplant/actions/runs/51817248351) of commit a8d95e7. The kind says where the difference showed first.

185 bugs: 101 caught by random programs, 2 only by a recorded program, 14 without an effect that a program can see, 2 survived, **66 not run yet**.
The translator as it is passed the same programs.

| Bug | File | Programs | Seen as |
| --- | --- | ---: | --- |
| pack: validity byte only for non-zero upper halves (2f869dd) | xlate.rs | 1 | state on leaving |
| unpack: validity ignored for zmm16-31 | xlate.rs | 1 | state at software instruction |
| LOW not taken before return | xlate.rs | 1 | state on leaving |
| cleared upper half: byte not cleared | xlate.rs | 1 | state at software instruction |
| byte not written although the model looks at it | xlate.rs | 1 | state at software instruction |
| rewind: scratch registers not recovered | xlate.rs | 1 | walk: lower half |
| borrowed general registers not given back | xlate.rs | 1 | walk: general register |
| scratch registers not restored before a software instruction | xlate.rs | 1 | walk: lower half |
| home not marked written | opt.rs | 1 | state at software instruction |
| scratch registers share a number while both are needed | opt.rs | 1 | walk: lower half |
| outside noted as inside | opt.rs | 1 | state at software instruction |
| continuing inside: registers with homes not filled | xlate.rs | 1 | state at software instruction |
| masked arithmetic computes on masked-off elements | xlate.rs | 1 | walk: mxcsr |
| second version: assumes empty zmm16-31 too | xlate.rs | 1 | state at software instruction |
| second version: its stretches unknown to the supervisor | xlate.rs | 1 | control |
| begin: borrowed registers taken back before they are borrowed | xlate.rs | 1 | walk: general register |
| pack: LOW not written | xlate.rs | 2 | state on leaving |
| cleared upper half: slot not zeroed | xlate.rs | 6 | state on leaving |
| guard changes the flags | xlate.rs | 6 | state at software instruction |
| guard: rcx not brought back | xlate.rs | 6 | state on leaving |
| landing: leads to the call instead of behind it | xlate.rs | 6 | control |
| call made by the translation: its return address is on the stack | xlate.rs | 6 | control |
| result still wanted after the copy | opt.rs | 6 | state at software instruction |
| approx: borrowed registers not returned for the model | approx.rs | 8 | state at software instruction |
| rsp moved while a lowering stores to memory | xlate.rs | 10 | state on leaving |
| approx: zeros and denormals computed | approx.rs | 10 | state on leaving |
| guard does not mark what it has settled | xlate.rs | 11 | state on leaving |
| written upper half: byte not set | xlate.rs | 11 | state on leaving |
| 128-bit result keeps bits 128..255 | xlate.rs | 11 | state on leaving |
| gather leaves its mask set | more.rs | 11 | state on leaving |
| approx: this CPU's own instruction is left in place | xlate.rs | 11 | state on leaving |
| approx: table of the other kind | approx.rs | 11 | state on leaving |
| approx: sign of a reciprocal lost | approx.rs | 11 | state on leaving |
| LOW not taken at a conditional jump out | xlate.rs | 14 | state on leaving |
| LOW not taken before an indirect jump | xlate.rs | 15 | state on leaving |
| borrowed vector registers not given back | opt.rs | 15 | walk: lower half |
| held: given back one instruction too late | opt.rs | 15 | walk: lower half |
| held: over an instruction that uses the register | opt.rs | 15 | walk: lower half |
| held: lent out a second time | opt.rs | 15 | walk: mxcsr |
| approx: scalar takes the rest from the destination | approx.rs | 20 | walk: lower half |
| rewind: general registers not recovered | xlate.rs | 23 | state after a rewind |
| rewind: homes not taken from the registers | xlate.rs | 23 | state after a rewind |
| room: endbr64 | xlate.rs | 25 | covered |
| rewind: home taken although the upper half is marked zero | xlate.rs | 37 | state on leaving |
| masked 128-bit merge keeps bits 128..255 | xlate.rs | 38 | state at software instruction |
| LOW not taken before a call | xlate.rs | 42 | state on leaving |
| side entry: settled registers not guarded | xlate.rs | 43 | state on leaving |
| landing: registers in use not saved | xlate.rs | 44 | state on leaving |
| landing: homes not loaded | xlate.rs | 44 | state on leaving |
| model: slots not marked valid | soft.rs | 49 | state on leaving |
| second version entered with upper halves in use | xlate.rs | 49 | state on leaving |
| known-zero survives a place where code is entered | xlate.rs | 56 | state on leaving |
| model: masks not written back | soft.rs | 65 | walk: mask |
| held: across a way out | opt.rs | 70 | state on leaving |
| jumps may overlap each other | xlate.rs | 73 | control |
| approx: parity of the exponent wrong way round | approx.rs | 75 | state on leaving |
| approx: old scalar form clears the rest | approx.rs | 75 | state on leaving |
| an SSE write counts as settling the upper half | xlate.rs | 87 | state on leaving |
| rewind: flags not recovered | xlate.rs | 95 | state at a real fault |
| half of the result written before the operand is loaded | xlate.rs | 107 | state after a rewind |
| LOW taken before scratch registers are restored | xlate.rs | 126 | state on leaving |
| vzeroupper: homes not loaded after | opt.rs | 129 | state on leaving |
| masked division divides by zero in masked-off elements | xlate.rs | 132 | state on leaving |
| a gather writes its destination early although it may fault | opt.rs | 133 | state at a real fault |
| constants taken for memory that never faults, and everything else too | opt.rs | 133 | state at a real fault |
| no guard after a call | xlate.rs | 142 | state on leaving |
| LOW taken for every register written anywhere | xlate.rs | 153 | state on leaving |
| room: branches of code elsewhere are not collected | xlate.rs | 176 | control |
| uncover: nothing taken out | xlate.rs | 235 | covered |
| held: forgotten in the record | opt.rs | 280 | state on leaving |
| rewind: borrowed vector registers not recovered | xlate.rs | 320 | state at a real fault |
| vzeroupper: homes not stored before | opt.rs | 348 | state on leaving |
| bounded: used in the first version too | xlate.rs | 350 | state on leaving |
| partial read of a slot sees the old slot | opt.rs | 360 | state on leaving |
| red zone overwritten when flags are saved | xlate.rs | 361 | state on leaving |
| held: forgotten where an instruction begins | xlate.rs | 374 | walk: lower half |
| approx: infinities and NaNs computed | approx.rs | 398 | state on leaving |
| copy removed although its source changes later | opt.rs | 433 | walk: lower half |
| known-one survives a call | xlate.rs | 458 | state at a real fault |
| byte not written although a memory access may fault first | xlate.rs | 458 | state at a real fault |
| masked comparison looks at masked-off elements | xlate.rs | 545 | walk: mxcsr |
| held: across a place where code is entered | opt.rs | 586 | state on leaving |
| room: the last overwritten byte | xlate.rs | 599 | covered |
| approx: tiny results computed | approx.rs | 603 | state at software instruction |
| side entry: assumed-valid registers not guarded | xlate.rs | 606 | state on leaving |
| resume after a rewind repeats the instruction | xlate.rs | 644 | state after a rewind |
| held: forgotten when an instruction faults | opt.rs | 737 | state at a real fault |
| uncover: jumps four bytes before are missed | xlate.rs | 1,181 | covered |
| bounded: every operand | xlate.rs | 1,399 | state on leaving |
| room: branch targets | xlate.rs | 2,889 | covered |
| room: the rest of a function that is translated in pieces | xlate.rs | 2,889 | covered |
| bounded: merging into an unbounded register | xlate.rs | 3,744 | state on leaving |
| guard compares only 128 bits | xlate.rs | 4,060 | state at a real fault |
| destination read between result and copy | opt.rs | 5,105 | state on leaving |
| result written early across an access that may fault | opt.rs | 5,794 | state at a real fault |
| flags: thought dead although an instruction reads them | xlate.rs | 8,403 | state on leaving |
| resume after a rewind skips the way out | xlate.rs | 13,899 | state at software instruction |
| known-zero survives a call | xlate.rs | 25,783 | state at software instruction |
| bounded: vpshufb by a bounded order | xlate.rs | 29,908 | state on leaving |
| bounded: one of two sources is enough | xlate.rs | 48,101 | state on leaving |
| second version: thought marked empty after a fault was dealt with | xlate.rs | 65,646 | state on leaving |

## Changes that cannot be seen

They alter the text of the translator but nothing a program can observe, as far as reading the code and counting the cases shows.

| Change | File | Why |
| --- | --- | --- |
| leaving right after a call: LOW taken anew | xlate.rs | nothing falls through from a call any more: the original call is executed, and its return leads to a place of its own |
| registers in use not saved after a software instruction | xlate.rs | their own values are still in the area from before it |
| room: places calls return to | xlate.rs | whatever covers such a place covers the end of the call before it, which is refused already |
| slow path of a lowering forgets the general registers it borrowed | xlate.rs | the saved values are still in the area |
| partial write of a slot does not reach its home | opt.rs | slots are only written whole between LOAD and LEAVE |
| home written while a lowering is outside | opt.rs | between OUT and BACK no slot is touched |
| copy removed although the copy is written in place | opt.rs | the next test in the same loop refuses that too |
| destination written between result and copy | opt.rs | no lowering writes the destination twice |
| outside begins before the registers are restored | opt.rs | one instruction early: a load from the area, which cannot fault. It would matter if the supervisor recovered a thread stopped at an arbitrary place |
| inside noted as outside | opt.rs | nothing behind LOAD in the same piece accesses the program's memory |
| approx: scalar loads sixteen bytes | approx.rs | only the lowest element counts; what the others hold, or the end of a page, can only send it to the model, which gives the same |
| second version: settled registers still thought marked empty | xlate.rs | what counts as marked empty includes a slot that is zero, and that is how they are settled |
| bounded: old forms clear the rest | xlate.rs | the list only names VEX and EVEX forms, so an old one never gets that far |
| begin: bytes that should be 0 left alone | xlate.rs | the byte is only out of date because the register is written again before anything reads it, and a signal handler sees no upper halves |

## Only seen by a recorded program

100,000 random programs did not notice these, but `tests/seq.txt` holds a program that does. Most of those come from runs of a million.

| Bug | File |
| --- | --- |
| second version: way out by what was known before the instruction | xlate.rs |
| bounded: vpermq by a bounded order | xlate.rs |

## Survived

- comparison: red zone overwritten (xlate.rs): a gap in the test: it entered generated code only where a call arrives or returns, and there the red zone holds nothing. The supervisor also enters it at the instruction that trapped, in the middle of a function. `within` in seqtest does that now; not run yet
- begin: said to be known where it depends on the way (xlate.rs): shows only where the state is put back, which few of the programs did. It is now run with SEQ_STEP=2; not run yet

## Not run yet

- SSE write does not dirty LOW (xlate.rs)
- supervisor told that everything is settled (xlate.rs)
- supervisor told that nothing is settled (xlate.rs)
- registers written on some paths not settled at entry (xlate.rs)
- registers written on some paths not settled after a call (xlate.rs)
- no guard at function entry (xlate.rs)
- LOW not taken right after a change (xlate.rs)
- LOW not taken right after the model changed a register (xlate.rs)
- vzeroupper forgets the registers in use here (opt.rs)
- original address kept on copied instructions (xlate.rs)
- guard compares its scratch register with itself (opt.rs)
- side entry: guard reads registers that were saved before (xlate.rs)
- comparison: changes the flags (xlate.rs)
- comparison: rcx not brought back (xlate.rs)
- comparison: rcx not brought back where the code has changed (xlate.rs)
- comparison: leaves out what is behind a branch (xlate.rs)
- comparison: the wrong part after a call (xlate.rs)
- room: constants that are read where they are (xlate.rs)
- room: calls themselves, behind the start (xlate.rs)
- room: calls themselves, at the start (xlate.rs)
- room: addresses taken in the code (xlate.rs)
- room: jump tables (xlate.rs)
- room: code behind an instruction that does not fall through (xlate.rs)
- room: targets of code elsewhere (xlate.rs)
- model: flags not written back (soft.rs)
- model: validity ignored for zmm0-15 (soft.rs)
- model: rax not taken from its slot (soft.rs)
- home not stored when leaving (opt.rs)
- home not loaded when entering (opt.rs)
- home not loaded by a side entry (xlate.rs)
- gather: destination and index share a number (opt.rs)
- fewer registers saved than used (opt.rs)
- registers with homes not saved (opt.rs)
- borrowed register saved in the wrong place (opt.rs)
- borrowed registers not noted for the rewind (opt.rs)
- lowering that goes outside does not return borrowed registers (opt.rs)
- {sae} leaves flags behind (xlate.rs)
- rewind: flags of the abandoned attempt stay (xlate.rs)
- general register borrowed after a load that may fault (xlate.rs)
- widening: first half computed before the second is loaded (xlate.rs)
- model: flags raised in the program are lost (soft.rs)
- model: MXCSR not restored (soft.rs)
- second version entered after a call with upper halves in use (xlate.rs)
- second version: only half of the registers looked at (xlate.rs)
- second version: rax lost on the way in (xlate.rs)
- second version: stale slots taken for zeros (xlate.rs)
- second version: zeroed slots not marked valid (xlate.rs)
- second version: zmm16-31 not looked at (xlate.rs)
- bounded: survives being overwritten (xlate.rs)
- bounded: survives being overwritten by an old form (xlate.rs)
- bounded: survives a call (xlate.rs)
- bounded: known at the function's entry (xlate.rs)
- bounded: one way to a place is enough (xlate.rs)
- begin: bytes that should be 1 left alone (xlate.rs)
- flags: thought dead behind a way out (xlate.rs)
- flags: thought dead although a memory access may fault (xlate.rs)
- flags: thought dead in front of an instruction for the model (xlate.rs)
- dress: registers not filled (xlate.rs)
- sahf: the overflow flag is lost (xlate.rs)
- sahf: rax not brought back (xlate.rs)
- sahf: flags as the lowering has left them (xlate.rs)
- sahf: rax borrowed without a note for the rewind (xlate.rs)
- compress: wrong order for one mask (more.rs)
- compress: wrong count for one mask (more.rs)
- compress: one dword too many stored (more.rs)
- compress: the ends of the operand not probed first (more.rs)
