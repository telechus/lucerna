# **Project Charter & Roadmap: lucerna**

lucerna is a modular Rust ray tracer built on a polar-affine scene architecture and organized into a multi-crate Cargo workspace.

> * **Core Engine Crates (lucerna-math, lucerna-scene, lucerna-render, lucerna-cli):** Licensed under GPL-3.0-or-later.  
> * **Documentation, Starter Templates & Examples (examples/, docs/):** Licensed under MIT-0 so users can copy, adapt, and embed scene starters and integration recipes without licensing friction.

## ---

**Architectural Vision & Design Boundaries**

lucerna is strictly a **scene evaluation and rendering engine**. It is designed to be feature-rich in light transport, geometry, and visual output while maintaining a clean boundary against simulation and procedural generation:

> * **External Physics & Simulation Integration:** lucerna will **not** embed a physics engine. Instead, lucerna-scene exposes a declarative state/delta ingestion boundary (Frame\<f64\> / Frame\<Dual64\> transforms, velocities, and updated vertex buffers) so external physics engines (e.g., Rapier, Avian, or custom solvers) can drive rigid-body and soft-body animations via library calls or .bson frame streams.  
> * **Decoupled Procedural Generation (lucerna-procgen):** Complex generative tooling (L-systems, recursion-scheme unfolders, procedural architecture/terrain) is planned as a separate companion crate/CLI (lucerna-procgen) that compiles down to standard lucerna-scene structures or .bson/.json assets loaded via includes.

### **Two-Layer Pipeline Overview**

| Layer | Components | Responsibilities |
| :---- | :---- | :---- |
| External Drivers & Authoring (MIT-0 Examples) | Scene Files (.toml / .json / .bson), lucerna-procgen, External Physics Drivers, 2D/Vector Assets (SVG / PDF / LaTeX / Images) | Produces scene descriptions, procedural L-systems/recursion schemes, rigid/soft-body transform & velocity streams, and external media. |
| Layer 1: Authoring & Scene Graph (GPL-3.0-or-later) | lucerna-math, lucerna-scene | Polar-affine algebra (Frame\<T\>, Stretch\<T\>), Spectrum, SurfaceCurve, multi-format SceneDescription, includes, FrameDelta, and AssetSource. |
| Layer 2: SIMD Render & Output (GPL-3.0-or-later) | Bake Pass, lucerna-render, lucerna-cli | Compiles scene graph into immutable RenderSnapshot (glam); runs SAH BVH, Whitted & Path integrators, BSDF/Medium/Portals, multi-AOV Framebuffer, StylePipeline, and OutputSinks. |

## ---

**Core Extensible Abstractions**

To support incremental development without heavy refactoring, lucerna locks in six orthogonal abstractions early:

> 1. **Spectrum (lucerna-math):** Abstract color/radiance trait (RgbSpectrum for fast rendering, HeroWavelengthSpectrum\<N\> for full spectral dispersion, complex IoR, and negative IoR).  
> 2. **SurfacePoint (lucerna-render):** Rich local-hit record returning t, normal, canonical (u, v), surface tangents (dp\_du, dp\_dv), principal curvatures, and face\_id (supporting per-face cube materials and intrinsic surface queries).  
> 3. **SurfaceCurve (lucerna-math / lucerna-scene):** Parametric curves embedded on surfaces (equators, meridians, geodesics) yielding Darboux frames for both **material distance fields** and **instance placement/sweeps**.  
> 4. **Medium & Environment (lucerna-render):** Spatial participating media (from analytic Beer-Lambert absorption to heterogeneous Delta Tracking) paired with pluggable miss-ray environments (HDRI maps and physical atmospheric sky models).  
> 5. **BSDF & Signal (lucerna-render / lucerna-scene):** Unified light-scattering interface (supporting both fast Whitted impulse/direct evaluation and Monte Carlo importance sampling) driven by unit-interval ($[0,1{]}^{2}\rightarrow R$) functional combinators.  
> 6. **Framebuffer & OutputSink (lucerna-render / lucerna-cli):** Multi-channel AOV framebuffers feeding a composable StylePipeline (Framebuffer \-\> Framebuffer) and pluggable output backends (Raster Images, Video, SVG, LaTeX/TikZ).

## ---

**Incremental Roadmap**

### **Milestone 1 — Core Math & Minimal Scene Foundation (Complete)**

> * **Workspace:** lucerna-math, lucerna-scene, lucerna-render, lucerna-cli with GPL-3.0-or-later SPDX headers.  
> * **Polar-Affine Algebra:** Frame\<T\>, Stretch\<T\>, Higham polar decomposition, cyclic Jacobi 3x3 eigensolver, lerp\_slerp interpolation, and proptest algebraic invariants.  
> * **Minimal Scene Vertical Slice:** Sphere, Plane, Point, InstanceDef, SceneDescription, and bake\_scene.

### **Milestone 2 — Minimal First Render & Core Traits (Next)**

> * **Forward-Compatible Interfaces:** Define Spectrum (RgbSpectrum), SurfacePoint (with (u, v), tangents, and face\_id), Framebuffer (RGBA \+ basic AOV slots), and OutputSink.  
> * **Camera & Sampling:** PinHoleCamera ray generation \+ zero-allocation per-pixel PixelSampler.  
> * **Shapes:** Canonical local-space intersections for Sphere, Plane, and Point.  
> * **Integrator:** WhittedRenderer (Lambertian direct lighting, Dirac mirror reflection, shadows), retained long-term as a fast scene-proofing and diagnostic mode.  
> * **Execution & Export:** rayon row-parallel render loop, MaxWhite / Reinhard / ACES tone mapping, and PNG/EXR export in lucerna-cli.  
> * **Examples & Docs Scaffold:** Initialize examples/ (MIT-0) with starter .toml/.json scenes.

### **Milestone 3 — Analytic Primitives, Meshes & Basic Optics**

> * **Analytic Shapes:** Box (per-face face\_id), Disc, Rectangle, Cylinder, Cone, Triangle, and Torus (quartic solver via roots) \+ proptest surface-sampling checks.  
> * **Triangle & Quad Meshes:** Indexed TriMesh and QuadMesh buffers with local-space SAH BVHs, instanced cleanly via RenderTransform.  
> * **Refractive Media & Skyboxes:** Transmissive BSDF, split-waterline per-ray initial\_media stack, homogeneous Beer-Lambert Medium, Total Internal Reflection (TIR), and Environment miss-ray evaluation (solid/gradient/equirectangular HDRI).  
> * **Baseline Procedural Pigments:** Checker, Grid, Hexagonal, Triangular, and stateless 3D Perlin/fBm noise.

### **Milestone 4 — Acceleration, Path Tracing & Motion Blur**

> * **Top-Level Acceleration:** Flat, cache-contiguous SAH binary BVH (Vec\<BvhNode\> with fixed \[u32; 64\] stack traversal) \+ criterion benchmarks.  
> * **Monte Carlo Path Tracer:** Unidirectional path tracing with cosine-weighted hemisphere sampling, Multiple Importance Sampling (MIS), and Next Event Estimation (NEE)—selectable alongside WhittedRenderer.  
> * **Animation & Motion Blur:** Frame\<Dual64\> automatic velocity extraction across shutter intervals and multi-frame sequence rendering.  
> * **Documentation:** mdBook \+ mdbook-railroad user manual and schema reference with MIT-0 runnable examples.

### **Milestone 5 — Math Extensions, Scene Composability & Diagnostics**

> * **Algebraic Extensions (lucerna-math):**  
  * **Volume-Preserving Shear:** Stretch::from\_shear(...) normalized to $\det (S)=1$ (unit-volume parallelepipeds).  
  * **Separate Scale & Skew Inspection:** QR/Cholesky decomposition helper on Stretch\<T\> to inspect scale and shear components independently without altering polar interpolation.  
> * **Scene Composability & External Driver Hooks (lucerna-scene):**  
  * Modular includes to import external .toml/.json/.bson sub-scenes into scoped namespaces with root Frame\<T\> transforms.  
  * FrameDelta / SceneState ingestion API for external physics engines to supply updated transforms, velocities, and deformed mesh buffers.  
  * Embedded render configuration in scene files (resolution, frame range, integrator choice, container format, camera/author EXR metadata).  
> * **Diagnostics & Deferred Relighting (lucerna-render):**  
  * Multi-layer OpenEXR output with rich AOVs: albedo, world normal, depth, UV, curvature, velocity, object/face ID, BVH node-traversal heatmaps, and intersection counts.  
  * **Deep G-Buffer Relighting:** Cache primary/first-bounce hit records to adjust direct light colors, positions, and intensities without retracing scene geometry.

### **Milestone 6 — Implicit, Vector & Neural/Radiance Primitives**

> * **Implicit & Algebraic Surfaces:**  
  * **Superquadrics & Supertoroids:** Hybrid Newton-Raphson / sphere-tracing root solvers in canonical local space.  
  * **SDFs & CSG (Union, Intersection, Difference, SmoothUnion):** Lipschitz-bounded sphere-traced SdfPrimitive nodes.  
> * **Intrinsic Surface Curves & Geodesics:**  
  * **SurfaceCurve:** Analytic curves (torus equators/poloidals, ellipsoid meridians) and numerical ODE/heat-method geodesics driving both material distance fields and Darboux-frame instance placement/sweeps.  
> * **2D Vector & Document Media (AssetSource):**  
  * Extruded 3D text (ttf-parser \+ lyon) and high-DPI/vector-evaluated SVG, PDF, and LaTeX pages (resvg / pdfium) mapped onto surfaces or planar cutouts.  
> * **Real-World Radiance Fields (3DGS & NeRF):**  
  * **3D Gaussian Splatting (3DGS):** Ray-ellipsoid intersection / volumetric alpha-blending BVH primitive supporting hybrid shadow casting and reflections alongside analytic geometry.  
  * **NeRF / Neural Volumes:** Ray-marching volume primitive over hash-grid/MLP density & radiance fields, unified under the Medium / volumetric integrator interface.  
> * **Companion Crate Kickoff (lucerna-procgen):**  
  * Separate procedural generation crate/CLI implementing L-systems and anamorphic (unfold) recursion schemes emitting standard lucerna-scene assets.

### **Milestone 7 — Functional Material Combinators & Complex Tilings**

> * **Unit-Interval Combinator DSL (Signal):**  
  * Composable functions over $[0,1{]}^{2}\rightarrow R$ (domain warping, wave distortion, corner rounding, smoothstep, curve distance) enabling algebraic deformations such as wavy grids or rounded corners.  
> * **Generalized & Aperiodic Tilings:**  
  * Regular, Archimedean, Penrose (P2/P3), and aperiodic Einstein monotile (Hat / Spectre) coordinate mappers returning (tile\_id, local\_uv, edge\_distance) into the combinator graph.

### **Milestone 8 — Full Spectral Optics, Volumetric Atmospheres & Portals**

> * **Full Spectral Rendering:**  
  * HeroWavelengthSpectrum path tracing with wavelength-dependent dispersion and CIE XYZ-to-RGB color management.  
> * **Advanced BSDFs & Subsurface Scattering:**  
  * Oren-Nayar diffuse, conductor Fresnel with **complex IoR** ($\eta +i\kappa$), dielectric/metamaterial Fresnel with **negative IoR** (inverted Snell refraction), Disney Principled BSDF, and Random-Walk Subsurface Scattering (SSS).  
> * **Heterogeneous Volumetrics & Physical Skies:**  
  * Delta-tracking (Woodcock tracking) heterogeneous fog/clouds over procedural noise or OpenVDB grids, paired with Hosek-Wilkie / Bruneton atmospheric sky models.  
> * **Non-Euclidean Ray Routing (Portals):**  
  * One-way inlaid portals and bidirectional doorway gates transforming rays and differentials via portal\_b.to\_world \* portal\_a.to\_local with recursion depth limits.

### **Milestone 9 — Open-Ended Style Pipelines & Multi-Format Output Sinks**

> * **Programmable StylePipeline (Framebuffer \-\> Framebuffer):**  
  * Composable image-space passes operating on AOVs (bilateral/Kuwahara filtering, Sobel/Laplacian contour extraction, irradiance quantization, paper/canvas grain, halftoning) enabling watercolor, cel animation, technical illustration, and custom visual styles.  
> * **Pluggable OutputSink Backends:**  
  * **Video:** Direct frame-stream piping to ffmpeg / rav1e (MP4, WebM, ProRes).  
  * **Vector & Typeset Export:** Silhouette, crease, and SurfaceCurve projection into clean **SVG** paths and **LaTeX / TikZ** vector diagrams.