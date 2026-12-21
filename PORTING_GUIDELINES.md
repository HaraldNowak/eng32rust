# Eng32 to Rust Porting Guidelines & Methodology

## 🎯 Core Rules & Workflow

1. **Granular Focus:**
   - Focus on **only one C++ source file (`.cpp`) and its corresponding header file (`.h`)** in `eng32/Eng32/` at a time.
   - For our current goal, the focus is **`enggpl.cpp` and `ENGGPL.H` (`GPolyList`, `GLightList`, `GPolyGroupList`)**.

2. **Header-Only Reference Rule:**
   - If information or interfaces from other classes in `eng32` are needed during porting, **refer to their header files (`.h`) only**.
   - **Do NOT read or inspect `.cpp` files** of other classes that are not currently being ported.

3. **Architecture & Status Tracking:**
   - Maintain and update `architecture.md` at the project root to track C++ classes, corresponding Rust modules, and their porting status.
   - Document current progress, achievements, and next steps in `STATUS.md` and `eng32rust/STATUS.md`.
   - Update both tracking files immediately after every completed goal or milestone.

4. **Safety & Fidelity:**
   - Ensure high-fidelity algorithmic parity with the C++ engine while leveraging Rust's ownership, safety, and type system.
   - Maintain 100% passing unit and integration tests across all ported components.
