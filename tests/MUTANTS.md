# Deliberate bugs

Each line is one bug put into the translator by `tools/mutants.py`, and how many random programs `seqtest` ran until it noticed
(at most 100,000). Commit b7b195a, run [51786817953](https://github.com/yafi-s/transplant/actions/runs/51786817953). The kind says where the difference showed first.

157 bugs: 139 caught by random programs, 2 only by a recorded program, 16 without an effect that a program can see, none unexplained. The translator as it is
passed the same 100,000 programs.

| Bug | File | Programs | Seen as |
| --- | --- | ---: | --- |
| unpack: validity ignored for zmm16-31 | xlate.rs | 1 | state on leaving |
| rewind: scratch registers not recovered | xlate.rs | 1 | walk |
| borrowed general registers not given back | xlate.rs | 1 | walk |
| fewer registers saved than used | opt.rs | 1 | walk |
| registers with homes not saved | opt.rs | 1 | walk |
| second version: rax lost on the way in | xlate.rs | 1 | walk |
| second version: stale slots taken for zeros | xlate.rs | 1 | state on leaving |
| begin: borrowed registers taken back before they are borrowed | xlate.rs | 1 | walk |
| dress: registers not filled | xlate.rs | 1 | state on leaving |
| pack: validity byte only for non-zero upper halves (2f869dd) | xlate.rs | 2 | state at software instruction |
| pack: LOW not written | xlate.rs | 2 | state on leaving |
| supervisor told that everything is settled | xlate.rs | 2 | state at software instruction |
| registers written on some paths not settled at entry | xlate.rs | 2 | state at software instruction |
| no guard at function entry | xlate.rs | 2 | state at software instruction |
| cleared upper half: byte not cleared | xlate.rs | 2 | state at software instruction |
| guard does not restore the flags | xlate.rs | 2 | state at software instruction |
| scratch registers not restored before a software instruction | xlate.rs | 2 | walk |
| 128-bit result keeps bits 128..255 | xlate.rs | 2 | state on leaving |
| gather leaves its mask set | more.rs | 2 | walk |
| home not stored when leaving | opt.rs | 2 | state at software instruction |
| home not loaded when entering | opt.rs | 2 | state at software instruction |
| home not marked written | opt.rs | 2 | state at software instruction |
| scratch registers share a number while both are needed | opt.rs | 2 | state at software instruction |
| outside noted as inside | opt.rs | 2 | state at software instruction |
| rewind: homes not taken from the registers | xlate.rs | 2 | state at software instruction |
| continuing inside: registers with homes not filled | xlate.rs | 2 | state at software instruction |
| supervisor told that nothing is settled | xlate.rs | 3 | state on leaving |
| cleared upper half: slot not zeroed | xlate.rs | 3 | walk |
| written upper half: byte not set | xlate.rs | 5 | state on leaving |
| vzeroupper forgets the registers in use here | opt.rs | 5 | walk |
| original address kept on copied instructions | xlate.rs | 6 | state at software instruction |
| model: rax not taken from its slot | soft.rs | 6 | state after the model |
| approx: borrowed registers not returned for the model | approx.rs | 8 | state at software instruction |
| model: validity ignored for zmm0-15 | soft.rs | 9 | state on leaving |
| landing: leads to the call instead of behind it | xlate.rs | 10 | control |
| call made by the translation: its return address is on the stack | xlate.rs | 10 | control |
| borrowed vector registers not given back | opt.rs | 11 | state at software instruction |
| room: targets of code elsewhere | xlate.rs | 11 | covered |
| room: branches of code elsewhere are not collected | xlate.rs | 11 | covered |
| borrowed register saved in the wrong place | opt.rs | 11 | state at software instruction |
| lowering that goes outside does not return borrowed registers | opt.rs | 11 | state at software instruction |
| model: flags raised in the program are lost | soft.rs | 11 | state after the model |
| model: MXCSR not restored | soft.rs | 11 | state after the model |
| approx: table of the other kind | approx.rs | 11 | state at software instruction |
| approx: zeros and denormals computed | approx.rs | 11 | state on leaving |
| approx: sign of a reciprocal lost | approx.rs | 11 | state at software instruction |
| LOW not taken before an indirect jump | xlate.rs | 15 | state on leaving |
| result still wanted after the copy | opt.rs | 16 | state on leaving |
| known-zero survives a place where code is entered | xlate.rs | 17 | state on leaving |
| LOW not taken before return | xlate.rs | 17 | state on leaving |
| LOW not taken before a call | xlate.rs | 17 | state on leaving |
| LOW not taken right after a change | xlate.rs | 17 | state on leaving |
| landing: homes not loaded | xlate.rs | 17 | state on leaving |
| guard does not mark what it has settled | xlate.rs | 18 | state after a fault in the model |
| model: slots not marked valid | soft.rs | 18 | state on leaving |
| masked arithmetic computes on masked-off elements | xlate.rs | 18 | state on leaving |
| second version: zeroed slots not marked valid | xlate.rs | 19 | state on leaving |
| model: masks not written back | soft.rs | 20 | walk |
| red zone overwritten when flags are saved | xlate.rs | 24 | state at software instruction |
| landing: registers in use not saved | xlate.rs | 31 | state on leaving |
| approx: this CPU's own instruction is left in place | xlate.rs | 42 | state on leaving |
| masked 128-bit merge keeps bits 128..255 | xlate.rs | 44 | state on leaving |
| second version: zmm16-31 not looked at | xlate.rs | 44 | state on leaving |
| SSE write does not dirty LOW | xlate.rs | 46 | state on leaving |
| LOW not taken at a conditional jump out | xlate.rs | 46 | state on leaving |
| room: endbr64 | xlate.rs | 48 | control |
| room: calls themselves, at the start | xlate.rs | 51 | control |
| second version: its stretches unknown to the supervisor | xlate.rs | 51 | control |
| approx: old scalar form clears the rest | approx.rs | 54 | state on leaving |
| home not loaded by a side entry | xlate.rs | 56 | state on leaving |
| approx: parity of the exponent wrong way round | approx.rs | 62 | walk |
| approx: scalar takes the rest from the destination | approx.rs | 62 | walk |
| rsp moved while a lowering stores to memory | xlate.rs | 65 | walk |
| room: jump tables | xlate.rs | 67 | control |
| LOW taken for every register written anywhere | xlate.rs | 69 | state on leaving |
| LOW taken before scratch registers are restored | xlate.rs | 90 | state on leaving |
| second version entered with upper halves in use | xlate.rs | 100 | state on leaving |
| an SSE write counts as settling the upper half | xlate.rs | 119 | state on leaving |
| copy removed although its source changes later | opt.rs | 122 | state on leaving |
| room: code behind an instruction that does not fall through | xlate.rs | 131 | covered |
| jumps may overlap each other | xlate.rs | 135 | control |
| room: addresses taken in the code | xlate.rs | 146 | control |
| red zone overwritten by the guard | xlate.rs | 151 | state at software instruction |
| approx: infinities and NaNs computed | approx.rs | 151 | state at software instruction |
| masked division divides by zero in masked-off elements | xlate.rs | 171 | state at software instruction |
| rewind: home taken although the upper half is marked zero | xlate.rs | 172 | state on leaving |
| rewind: general registers not recovered | xlate.rs | 182 | state at a real fault |
| byte not written although the model looks at it | xlate.rs | 203 | state at software instruction |
| rewind: flags not recovered | xlate.rs | 204 | state at a real fault |
| uncover: nothing taken out | xlate.rs | 227 | covered |
| {sae} leaves flags behind | xlate.rs | 230 | state on leaving |
| half of the result written before the operand is loaded | xlate.rs | 252 | state after a rewind |
| bounded: used in the first version too | xlate.rs | 258 | state on leaving |
| room: the last overwritten byte | xlate.rs | 271 | control |
| approx: tiny results computed | approx.rs | 271 | state on leaving |
| resume after a rewind repeats the instruction | xlate.rs | 275 | walk |
| second version: assumes empty zmm16-31 too | xlate.rs | 311 | state on leaving |
| room: calls themselves, behind the start | xlate.rs | 321 | control |
| side entry: settled registers not guarded | xlate.rs | 331 | state on leaving |
| byte not written although a memory access may fault first | xlate.rs | 354 | state at a real fault |
| no guard after a call | xlate.rs | 369 | state on leaving |
| partial read of a slot sees the old slot | opt.rs | 499 | state on leaving |
| second version entered after a call with upper halves in use | xlate.rs | 514 | state on leaving |
| vzeroupper: homes not loaded after | opt.rs | 518 | state on leaving |
| LOW not taken right after the model changed a register | xlate.rs | 563 | state on leaving |
| vzeroupper: homes not stored before | opt.rs | 570 | state on leaving |
| side entry: assumed-valid registers not guarded | xlate.rs | 742 | state on leaving |
| uncover: jumps four bytes before are missed | xlate.rs | 814 | covered |
| bounded: survives a call | xlate.rs | 978 | state on leaving |
| rewind: borrowed vector registers not recovered | xlate.rs | 1,240 | state at a real fault |
| borrowed registers not noted for the rewind | opt.rs | 1,240 | state at a real fault |
| known-one survives a call | xlate.rs | 1,424 | state on leaving |
| bounded: every operand | xlate.rs | 1,472 | state on leaving |
| bounded: survives being overwritten | xlate.rs | 1,472 | state on leaving |
| room: the rest of a function that is translated in pieces | xlate.rs | 1,668 | covered |
| room: branch targets | xlate.rs | 1,978 | covered |
| guard compares its scratch register with itself | opt.rs | 2,333 | state on leaving |
| guard compares only 128 bits | xlate.rs | 3,807 | state on leaving |
| side entry: guard reads registers that were saved before | xlate.rs | 3,809 | state on leaving |
| destination read between result and copy | opt.rs | 3,810 | state at software instruction |
| masked comparison looks at masked-off elements | xlate.rs | 3,871 | state on leaving |
| registers written on some paths not settled after a call | xlate.rs | 5,024 | state at software instruction |
| bounded: known at the function's entry | xlate.rs | 5,270 | state on leaving |
| constants taken for memory that never faults, and everything else too | opt.rs | 6,434 | walk |
| result written early across an access that may fault | opt.rs | 13,488 | state after a rewind |
| bounded: one of two sources is enough | xlate.rs | 17,483 | state on leaving |
| bounded: one way to a place is enough | xlate.rs | 17,483 | state on leaving |
| second version: only half of the registers looked at | xlate.rs | 17,564 | state at software instruction |
| begin: said to be known where it depends on the way | xlate.rs | 18,716 | state at software instruction |
| resume after a rewind skips the way out | xlate.rs | 20,574 | walk |
| bounded: merging into an unbounded register | xlate.rs | 21,758 | state on leaving |
| bounded: vpermq by a bounded order | xlate.rs | 28,149 | state on leaving |
| general register borrowed after a load that may fault | xlate.rs | 29,139 | state after a rewind |
| begin: bytes that should be 1 left alone | xlate.rs | 34,393 | walk |
| second version: thought marked empty after a fault was dealt with | xlate.rs | 40,271 | state on leaving |
| bounded: survives being overwritten by an old form | xlate.rs | 47,821 | state on leaving |
| widening: first half computed before the second is loaded | xlate.rs | 53,431 | state at a real fault |
| bounded: vpshufb by a bounded order | xlate.rs | 75,247 | state on leaving |
| known-zero survives a call | xlate.rs | 83,867 | state at software instruction |

## Changes that cannot be seen

They alter the text of the translator but nothing a program can observe, as far as reading the code and counting the cases shows.

| Change | File | Why |
| --- | --- | --- |
| leaving right after a call: LOW taken anew | xlate.rs | nothing falls through from a call any more: the original call is executed, and its return leads to a place of its own |
| registers in use not saved after a software instruction | xlate.rs | their own values are still in the area from before it |
| room: places calls return to | xlate.rs | whatever covers such a place covers the end of the call before it, which is refused already |
| slow path of a lowering forgets the general registers it borrowed | xlate.rs | the saved values are still in the area |
| model: flags not written back | soft.rs | nothing that sets flags is left to the model: ktest, kortest and the comparisons all have lowerings |
| partial write of a slot does not reach its home | opt.rs | slots are only written whole between LOAD and LEAVE |
| home written while a lowering is outside | opt.rs | between OUT and BACK no slot is touched |
| copy removed although the copy is written in place | opt.rs | the next test in the same loop refuses that too |
| destination written between result and copy | opt.rs | no lowering writes the destination twice |
| gather: destination and index share a number | opt.rs | a gather also reads its destination, so that has its number before the index is given up |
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
| rewind: flags of the abandoned attempt stay | xlate.rs |
| second version: way out by what was known before the instruction | xlate.rs |

## Added later

Tried by itself on commit 43af623, run [51793503060](https://github.com/yafi-s/transplant/actions/runs/51793503060), and not in the numbers above.

| Bug | File | Programs | Seen as |
| --- | --- | ---: | --- |
| a gather writes its destination early although it may fault | opt.rs | 1,817 | state at a real fault |
