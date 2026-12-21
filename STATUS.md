# eng32rust Project Status & Progress Report

**Date:** December 21, 2026  
**Module:** `eng32rust` 3D Level & BSP Rendering Engine

---

## 1. Current Status
- **Core Pipeline:** GPU-accelerated rendering pipeline built with `wgpu` and hardware Z-buffering fully functional in headless environments.
- **BSP Tree Engine:** 100% unit tests passing (24 comprehensive BSP unit tests).
- **Polygon List & Light List (`enggpl.cpp` / `ENGGPL.H`):** Fully ported `GPolyList` (`record_min_max_values`, `shall_render`, `find_poly_by_id`) and `GLightList` (`animate`) with 10 dedicated unit tests.
- **Dynamic Objects & Door Animations (`GDynObject`, `GDoor`):** Fully ported door state machine (`Closed`, `Opening`, `Open`, `Closing`), auto-close timers, locking, and dynamic object movement/updating with dedicated unit tests.
- **Lighting Engine (`GLight` & `GLightList`):** Ported inverse-square law / distance lighting intensity calculations and animation counter handling.
- **End-to-End Level Rendering:** Verified `Union.gpt` rendering using `GPolyList`, `GLightList`, and BSP trees (`gpl_world_render_test.rs` generating `gpl_world_render_output.png`).
- **Player Movement & Input Translation (`engint.cpp` / `gmain.cpp`):** Fully ported player controller (`src/player.rs`) supporting forward/backward movement, strafing, turning, velocity/acceleration integration, and BSP contact collision detection.
- **Main Engine Application Loop (`src/gmain.rs`):** Fully ported main application loop and runtime orchestration (`GameApp`) combining input processing, movement with BSP collision restriction, object/door/light animation, and GPU rendering frames.
- **Test Suite:** 126 passing unit and integration tests with zero failures.

---

## 2. Porting Methodology & Guidelines
- **Single C++/Header Pair Focus:** All porting tasks target exactly one `.cpp` and `.h` pair at a time (`enggpl.cpp` / `ENGGPL.H`).
- **Header-Only Reference Rule:** References to external classes are restricted to header files (`.h`) only.
- **Seamless Continuity:** All markdown tracking files (`eng32rust/PLAN.md`, `eng32rust/STATUS.md`, `eng32rust/architecture.md`, `PORTING_GUIDELINES.md`) are kept fully updated.

---

## 3. Next Steps
1. **Advanced Physics & Collision Response (`test_contact` refinement & sliding collision).**
2. **System I/O & GPT Resource Serialization.**
3. **Interactive Player Controller & Main Loop Integration (`Wmain`).**
