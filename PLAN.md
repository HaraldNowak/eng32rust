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

### 🚀 Phase 3: Spatial Partitioning & Environment (UPCOMING)
*   **Focus**: The core spatial intelligence of the engine.
*   **Key Components**:
    *   **BSP System**: `GBSPNode` (implementing the recursive spatial tree).
    *   **World Management**: `GWorld` (the central engine singleton).
    *   **Object Lists**: `GLightList`, `GPolyList`, `GRoomList`.
    *   **Lighting**: `GLight` structures and light-driven visibility logic.
*   **Goal**: Allow the engine to "understand" 3D space and spatial relationships.

### 🚀 Phase 4: Engine Modules & Algorithms (UPCOMING)
*   **Focus**: Implementing the functional logic of the engine.
*   **Key Components**:
    *   **Rendering Pipeline**: `GPolygon::Paint`, `GPolygon::Project`, and the projection-to-screen pipeline.
    
    *   **Collision & Physics**: `GPolygon::CheckIntersection`, `GPolygon::SplitPolygon`, and the intersection testing algorithms.
    *   **Lighting & Shading**: `GPolygon::StaticLighting` and Gouraud shading implementation.
    *   **System Modules**: Audio (`GSound`), Textures (`GTexture`), and Input (`GController`).

### 🚀 Phase 5: Orchestration & I/O (FINAL)
*   **Focus**: Bringing the engine to life and making it usable.
*   **Key Components**:
    *   **Main Loop**: The `Wmain` entry point and the core engine update loop.
    *   **System I/O**: File loading/saving (GPT format), engine configuration, and resource management.
    *   **Plugin System**: The `GController` and external interface layers.
    *   **Integration**: Creating a bridge/wrapper to allow the engine to run as a standalone or library.

---

## 🛠️ Technical Constraints
*   **Math**: Uses `nalgebra` or custom high-performance primitives for 3D math.
*   **Safety**: Zero use of `unsafe` unless strictly necessary for FFI or extreme performance-critical segments (e.g., specific buffer manipulations).
*   **API Compatibility**: The Rust API should remain recognizable to those familiar with the C++ engine, but use idiomatic Rust patterns (`Option`, `Result`, `Iterators`).

## 📅 Tracking
*   **Status**: 40% Complete.
*   **Next Session**: Beginning Phase 3 (BSP and World Management).
