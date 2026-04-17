---
description: "Task list for EPT-based Stealth Memory Introspection Driver"
---

# Tasks: EPT-based Stealth Memory Introspection

**Input**: Design documents from `/specs/001-ept-memory-hook/`
**Prerequisites**: plan.md (detailed 5-step VT-x/EPT architecture), spec.md (3 prioritized user stories), research.md (Intel SDM decisions, matrix-rs comparison), data-model.md (VMCS, EPT, HookManager), quickstart.md
**Tests**: Tests are included where critical for hypervisor stability and stealth validation (TDD approach for kernel driver).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story. All tasks follow strict checklist format.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (US1, US2, US3)
- All paths are exact and immediately actionable

## Path Conventions

- Single project layout per project rules: `src/` and `tests/` at repository root
- Hypervisor code isolated in clear modules: `vmx/`, `ept/`, `hypercall/`, `process/`, `utils/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialize Rust kernel driver project compatible with `windows-drivers-rs` and WDK.

- [x] T001 Create project structure per plan.md (`src/vmx/`, `src/ept/`, `src/hypercall/`, `src/process/`, `src/utils/`, `tests/`)
- [x] T002 Configure `Cargo.toml` with `#![no_std]` dependencies including `windows-drivers-rs`, `wdk`, `wdk-sys`
- [ ] T003 [P] Setup WDK build configuration and kernel driver manifest (`Cargo.toml`, build.rs)
- [x] T004 Create root `src/lib.rs` with `DriverEntry` and `DriverUnload` stubs using WDF bindings
- [x] T005 [P] Add comprehensive `DbgPrint` logging macros in `src/utils/debug.rs`

**Checkpoint**: Project builds as a valid Windows kernel driver (`cargo check` succeeds).

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core VT-x/EPT infrastructure required before any stealth memory operations. **Must complete before any US tasks.**

**⚠️ CRITICAL**: All subsequent tasks depend on successful VMX initialization and EPT table management.

- [x] T006 Implement CPUID-based VT-x and EPT capability detection in `src/vmx/processor.rs` (CPUID.1:ECX.VMX[5], CPUID.0xA.EBX.EPT)
- [x] T007 [P] Create `VmxProcessor` struct and per-CPU state management (VMXON region allocation) in `src/vmx/processor.rs`
- [x] T008 Implement safe `vmxon` wrapper with proper error handling and `unsafe` block (reference Intel SDM Vol.3C Ch.24) in `src/vmx/processor.rs`
- [x] T009 Design and implement 4-level EPT page table structures (`EptEntry`, `EptTable`) matching Intel SDM in `src/ept/table.rs`
- [x] T010 Implement VMCS programming (Host-State, Guest-State, VM-Execution Controls with EPT+MTF+#VE enabled) in `src/vmx/vmcs.rs`
- [x] T011 Create centralized `HookManager` and hypercall dispatch table based on data-model.md in `src/hypercall/handler.rs`
- [x] T012 Implement basic VMEXIT handler skeleton (reason 18=VMCALL, 48=EPT Violation, MTF) in `src/vmx/exit.rs`

**Checkpoint**: Driver can successfully enter VMX Root Mode on all logical processors, build valid EPT tables, and handle basic VMEXITs without BSOD. Foundation ready for stealth hooks.

---

## Phase 3: User Story 1 - Undetectable Process Memory Inspection (Priority: P1) 🎯 MVP

**Goal**: Read arbitrary memory from a target process without triggering detection by anti-cheat, EDR, or the process itself.

**Independent Test**: Attach to a target process, read protected memory regions, verify target process and monitoring tools show no signs of external access.

### Implementation for User Story 1

- [x] T013 [US1] Implement process targeting and VAD walking to resolve VA → GPA in `src/process/target.rs`
- [x] T014 [P] [US1] Implement EPT hook mechanism: modify EPT entry to trigger #VE on target GPA (`src/ept/hook.rs`)
- [x] T015 [US1] Implement EPT Violation handler (#VE) that redirects to shadow page in `src/ept/hook.rs`
- [x] T016 [US1] Implement MTF (Monitor Trap Flag) single-step to safely execute original instruction then restore mapping
- [x] T017 [US1] Implement `READ_PHYSICAL` VMCALL handler (hypercall 0x1000) using safe memory copy in `src/hypercall/handler.rs`
- [ ] T018 [US1] Add stealth validation (no detectable page permission changes, timing consistency) in `src/ept/hook.rs`
- [ ] T019 [US1] Integrate US1 read flow in main driver dispatch (`src/lib.rs`)

**Checkpoint**: User Story 1 is fully functional and independently testable. Can read memory from target process with zero detection. **This is the MVP.**

---

## Phase 4: User Story 2 - Undetectable Process Memory Modification (Priority: P2)

**Goal**: Write to memory in target processes without detection for exploit research and memory corruption analysis.

**Independent Test**: Modify values in target process (e.g. health, pointers), verify change takes effect while target and monitoring tools remain unaware.

### Implementation for User Story 2

- [x] T020 [US2] Extend `WRITE_PHYSICAL` VMCALL handler (hypercall 0x1001) with write protection handling in `src/hypercall/handler.rs`
- [x] T021 [P] [US2] Implement shadow page write-back and original page synchronization logic in `src/ept/hook.rs`
- [x] T022 [US2] Add memory permission boundary handling and access violation recovery (FR-007) in `src/ept/hook.rs`
- [x] T023 [US2] Implement state restoration capability (save/restore original bytes) for safe write operations
- [x] T024 [US2] Add comprehensive logging and error reporting for write operations
- [x] T025 [US2] Integrate with US1 components for unified read/write API

**Checkpoint**: Both US1 and US2 work independently. Memory can be read and written stealthily.

---

## Phase 5: User Story 3 - Process Selection and Targeting (Priority: P3)

**Goal**: Support selecting specific processes by name or PID for focused memory operations.

**Independent Test**: Provide different process identifiers; verify operations only affect selected target and invalid IDs produce clear errors.

### Implementation for User Story 3

- [x] T026 [US3] Implement `SET_TARGET_PROCESS` hypercall (0x1002) with PID and process name resolution in `src/process/target.rs`
- [x] T027 [P] [US3] Create `TargetProcessContext` with EPROCESS and DTB management per data-model.md
- [x] T028 [US3] Implement process isolation in EPT hook routing (only hook pages belonging to target process)
- [x] T029 [US3] Add validation for invalid PIDs/process names with clear DbgPrint feedback
- [x] T030 [US3] Support multiple concurrent target processes with context switching

**Checkpoint**: All three user stories are independently functional.

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Stability, comprehensive testing, documentation, and production readiness.

- [x] T031 [P] Add extensive DbgPrint instrumentation across all VMEXIT paths and critical decisions
- [ ] T032 Implement hardware validation tests (CPUID, VMXON success, EPT table integrity) in `tests/hardware/`
- [ ] T033 [P] Create stealth validation test suite (timing analysis, EDR simulation, anti-analysis resistance) in `tests/stealth/`
- [ ] T034 Implement integration tests using user-mode client (per quickstart.md) in `tests/integration/`
- [x] T035 Add proper driver unload cleanup (`vmxoff`, EPT teardown, memory freeing) in `src/lib.rs`
- [x] T036 [P] Update documentation: expand quickstart.md with real usage examples and troubleshooting
- [ ] T037 Performance optimization and EPT cache management (INVEPT, INVVPID where appropriate)
- [ ] T038 Final security hardening and edge case handling (process termination during hook, high load, BSOD prevention)
- [x] T039 Run full validation against success criteria (SC-001 through SC-005) and update rules if needed

**Checkpoint**: Driver is production-ready for security research, fully stealthy, stable, and well-documented.

---

## Dependencies & Execution Order

### Phase Dependencies

- **Phase 1 (Setup)**: No dependencies
- **Phase 2 (Foundational)**: Depends on Phase 1 — **Blocks all user stories**
- **User Story Phases (3-5)**: All depend on Phase 2 completion. Stories are designed to be mostly independent after foundation.
- **Phase 6 (Polish)**: Depends on all previous phases

### User Story Dependencies

- **US1 (P1 - Memory Read)**: Can start immediately after Phase 2. Forms the MVP.
- **US2 (P2 - Memory Write)**: Depends on US1 infrastructure (EPT hook + shadow page system) but can be developed in parallel on separate files.
- **US3 (P3 - Process Targeting)**: Can be developed in parallel with US1/US2 after Phase 2; primarily extends the targeting layer.

### Parallel Opportunities

- All `[P]` tasks (different files/modules) can run in parallel
- T007-T010 (VMX + EPT infrastructure) have some sequencing but significant parallel work in different modules
- US1, US2, and US3 implementation tasks can be worked on in parallel by multiple developers after Phase 2
- All test tasks marked `[P]` can run in parallel

### Parallel Example: Foundational Phase

```bash
# Can be launched together:
Task T007: VmxProcessor struct (src/vmx/processor.rs)
Task T009: EPT table structures (src/ept/table.rs)
Task T011: HookManager skeleton (src/hypercall/handler.rs)
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 + Phase 2 (Foundation)
2. Complete Phase 3 (US1 - Read capability)
3. **STOP and VALIDATE**: Test stealthy memory read independently against success criteria
4. This delivers core research value immediately

### Incremental Delivery

1. Foundation → Read (MVP)
2. Add Write (US2) → Full read/write capability
3. Add Process Selection (US3) → Production research tool
4. Polish phase for stability, testing, and documentation

### Parallel Team Strategy

With multiple developers:
1. Team completes Phase 1+2 together
2. Developer A: US1 (Read + EPT Violation handler)
3. Developer B: US2 (Write + shadow page logic)
4. Developer C: US3 (Process targeting + VMCALL interface)
5. All integrate cleanly via shared `HookManager` and `VmxProcessor`

---

## Notes

- **[P] tasks** = different files, minimal dependencies — ideal for parallel development
- **[Story] labels** provide full traceability to spec.md user stories
- Each User Story is independently testable after its phase
- All `unsafe` blocks in VMX/EPT code **must** include Intel SDM chapter references in comments
- Every task is specific enough for an LLM coding assistant to complete without further clarification
- Commit after each task or logical group using the speckit git hooks
- The final driver will be a modern, maintainable Rust alternative to `matrix-rs` with superior type safety and logging

**Total Tasks**: 39  
**MVP Scope**: Complete through T019 (User Story 1)  
**Ready for Implementation**: Run `/speckit.implement` to begin automated execution.