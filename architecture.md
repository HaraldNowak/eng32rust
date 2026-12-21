# Architecture & Porting Status: Eng32 Engine to Rust

## 🏗️ C++ Classes vs. Rust Modules & Porting Status

| C++ Class / File | C++ Header | Rust Module / File | Status | Key Features / Notes |
|------------------|------------|--------------------|--------|----------------------|
| `GCoord`, `GVect`, `GTCoord` | `types.h`, `ENGVEC.H` | `src/primitives.rs` | ✅ Completed | 3D vectors, dot/cross products, coordinate types (`f32`). |
| `GList<T>` | `Englist.h` | `src/collections.rs` | ✅ Completed | Safe ownership-aware collection wrapper replacing template lists. |
| `GPolygon`, `GProjectedPolygon`, `GPolyGroup` | `ENGGP.H` | `src/polygon.rs` | ✅ Completed | Base polygon structures, projection, intersection, splitting. |
| `GBSPNode` | `Engbsp.h` | `src/bsp.rs`, `src/bsp_tests.rs` | ✅ Completed (24 tests) | Recursive BSP tree spatial partitioning, building, ray/box culling. |
| `GPolyList`, `GLight`, `GLightList` | `ENGGPL.H`, `englight.h` | `src/world.rs`, `src/light.rs` | ✅ Completed | Polygon list bounding boxes, visibility, ID lookup, inverse-square lighting intensity calculations. |
| `GRoom`, `GRoomBoundingBox` | `engroom.h` | `src/room.rs` | ✅ Completed | Room structures and bounding box containment checks. |
| `GDoor` | `engdoor.h` | `src/door.rs` | ✅ Completed | Door state machine (`Closed`, `Opening`, `Open`, `Closing`), auto-close timers, locking. |
| `GDynObject` | `engdyn.h` | `src/dyn.rs` | ✅ Completed | Dynamic objects, velocity-based movement updating, and orientation tests. |
| `GWorld` | `ENGWRLD.H` | `src/world.rs` | ✅ Completed | World loading (.gpt files), entity management. |
| Rendering Pipeline & Textures | `ENGGLID.H`, `engtext.h` | `src/render.rs`, `src/texture.rs`, `src/render_pipeline.rs` | ✅ Completed | WGPU headless rendering, Z-buffering, texture loading (.ind, .bmp), end-to-end PNG export. |
| Player & Movement Controller | `engint.cpp`, `gmain.cpp` | `src/player.rs` | ✅ Completed | Keyboard input translation, camera yaw/pitch angles, speed/acceleration integration, and contact collision correction. |
| Main Engine App Loop & Orchestration | `gmain.cpp`, `Wmain.cpp` | `src/gmain.rs` | ✅ Completed | Main game loop orchestration, tick updating, door/light/object animation, and collision-restricted rendering. |

---
*Located at `eng32rust/architecture.md`. All 126 tests passing successfully with modular component separation.*
