# Porting Plan: Eng32 Engine to Rust

## 🎯 Objective
To perform a high-fidelity, safe, and performant port of the `eng32` engine from C++ to Rust, preserving the modular architecture and core algorithmic logic while leveraging Rust's modern safety and concurrency features.

## 🏗️ Strategy
The port follows a **bottom-up approach**. We build the fundamental mathematical and data-structure primitives first, ensuring that higher-level systems (like BSP trees and rendering pipelines) have a stable and type-safe foundation to rely on.

---

## 🚀 Execution Phases

### ✅ Phase 1: Mathematical Primitives (COMPLETED)
*   **Focus**: Low-level numerical types and vector math.
*   **Key Components**: `GCoord`, `GTCoord`, `GVect`, `GVect5`.
*   **Achievements**: Implemented basic vector operations (dot product, length, scaling) and coordinate type definitions using `f32`.

### ✅ Phase 2: Collections & Basic Geometry (COMPLETED)
*   **Focus**: Data structures for managing engine objects and basic polygon definitions.
*   **Key Components**: `GList<T>` (Rust-idiated replacement for C++ template lists), `GPolygon` (base structure), `GProjectedPolygon`, `GPolyGroup`.
*   **Achievements**: Replaced manual pointer-based memory management with safe, ownership-aware `Vec<T>` wrappers.

### ✅ Phase 3: Spatial Partitioning & Environment (COMPLETED)
*   **Focus**: The core spatial intelligence of the engine.
*   **Key Components**:
    *   **BSP System**: `GBSPNode` (recursive spatial tree, culling, ray intersection, contact tests, and 24 unit tests).
    *   **World Management**: `GWorld`, `GRoom`, `GRoomBoundingBox`.
    *   **Object Lists**: `GPolyList` (`record_min_max_values`, `shall_render`, ID lookups, +10 unit tests), `GLightList` (`animate`).
*   **Achievements**: Fully ported `enggpl.cpp` / `ENGGPL.H` structures, verified Union.gpt multi-room rendering, and created end-to-end integration test (`gpl_world_render_test.rs`).

### ✅ Phase 4: Engine Modules & Algorithms (COMPLETED / IN PROGRESS)
*   **Focus**: Implementing the functional logic of the engine with clean modular separation (`light.rs`, `room.rs`, `door.rs`, `dyn.rs`).
*   **Key Components**:
    *   **Doors & Animation**: `GDoor` state machine (`Closed`, `Opening`, `Open`, `Closing`), auto-close timers, and locking (`src/door.rs`).
    *   **Dynamic Objects**: `GDynObject` movement updates and orientation testing (`src/dyn.rs`).
    *   **Lighting Engine**: Inverse-square attenuation intensity calculations and light lists (`src/light.rs`).
    *   **Rooms**: Room bounding boxes and containment logic (`src/room.rs`).

### 🚀 Phase 5: Orchestration & I/O (FINAL)
*   **Focus**: Bringing the engine to life and making it usable.
*   **Key Components**:
    *   **Main Loop**: `Wmain` entry point and core engine update loop.
    *   **System I/O**: GPT file loading/saving, resource management.
    *   **Plugin System**: `GController` and external interface layers.

---

## 🛠️ Technical Constraints & Methodology
*   **Modular Architecture**: Each C++ subsystem (`.cpp`/`.h` pair) maps to dedicated Rust modules (`light.rs`, `room.rs`, `door.rs`, `dyn.rs`).
*   **Tracking**: Maintain and update `eng32rust/architecture.md`, `eng32rust/STATUS.md`, and `eng32rust/PLAN.md` after every completed goal.
*   **Safety & Testing**: Zero unsafe code, 123 passing unit/integration tests with visual regression verification.
