# Document 01 — Universe #1 Brain Experience Director Spec (Version 1.0)

## UNIVERSE #1 GOLDEN RULE
Every visual element must represent an actual cognitive process. Nothing may exist only for decoration. Every color, every animation, every particle, every glow, every movement, every sound, and every camera motion must correspond to a real runtime state, brain subsystem, or cognitive event.

---

## Never Break These Rules
1. **Brain is Always Center**: The neural model center coordinate `(0, 0, 0)` is the center of the world. No camera movement may displace the brain permanently from the focus lock.
2. **Camera is Never Static**: The camera must continuously perform a slow, organic handheld drift to maintain depth perspective.
3. **Brain Always Breathes**: The internal core spheres and outer meshes must continuously expand and contract to simulate respiration.
4. **No Flat UI**: Flat, 2D menus or generic dashboard widgets are strictly rejected. Every UI component must have depth, backplate blurs, and glassmorphism.
5. **No Static Colors**: All visual colors must pulse or shift slightly based on local cognitive activity.
6. **No Random Animations**: All animations must be triggered by real event buses or scheduler ticks.
7. **Everything Must Represent Cognition**: Visual details must mirror software status; if a system slows down, its visual representative must react in latency.

---

## Brain Visual Hierarchy
Visual assets must reflect the structural depth of the software architecture:
```
Universe (Global State)
  └── Environment (Lighting & Atmosphere)
        └── Brain (Unified Procedural Geometry)
              └── Lobes (Regional Mesh Partitions)
                    └── Software Systems (Functional Clusters)
                          └── Subsystems (Neuron Groups)
                                └── Nodes (Individual Coordinates)
                                      └── Signals (Bezier Spline Paths)
                                            └── Particles (Flowing Stream Data Packets)
```

---

## Rendering Priority
To guarantee 60 FPS performance on all systems, the render order must be strictly governed:
*   **Priority 1: Brain Surface** (MeshBasicMaterial, low opacity, DoubleSide outer skin).
*   **Priority 2: Signals** (Emissive Bezier splines, additive glowing curves).
*   **Priority 3: Particles** (BAS PointBufferGeometry, high-density coordinate points).
*   **Priority 4: HUD** (Frosted glassmorphism panels, CSS3D overlays).
*   **Priority 5: Debug** (Coordinate markers, bounding boxes, Leva GUI controls).

---

## Visual Features Spec

### Camera Director

#### Universe #1 Difference
Current Brain (Baseline)
↓ Simple orbit rotation with manual mouse control. Static camera focus.
Universe #1
↓ AI-controlled cinematography with organic handheld camera drift and smooth spline transitions tracking cognitive operations.

#### Current Status
✔ Existing

#### Existing Implementation
- [views/AbstractApplication.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/views/AbstractApplication.js) (Lines 15-21: camera initialization)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 200-220: intro camera transition)
- [services/thinkingAnimation.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/thinkingAnimation.js) (Lines 145-165: transition camera location targets)

#### Action
Modify

#### Reason
Current camera orbits on a fixed path and jumps abruptly during transitions, violating the spatial storytelling rule of Universe #1.

#### Expected Result
- Integrate handheld camera noise drift using Perlin or trigonometric noise:
  $$Camera.x = Orbit.x + \sin(uTime \times 0.5) \times 12.0 + \cos(uTime \times 0.23) \times 6.0$$
  $$Camera.y = Orbit.y + \cos(uTime \times 0.4) \times 10.0 + \sin(uTime \times 0.31) \times 5.0$$
- Lock camera target onto the active subsystem node dynamically during execution cycles.
- Implement smooth Bezier spline transitions between camera zoom targets (e.g., from overview to Memory vectors).

#### Files Expected To Change
- [views/AbstractApplication.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/views/AbstractApplication.js)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)
- [services/thinkingAnimation.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/thinkingAnimation.js)

#### Acceptance Criteria
- No sudden camera coordinate jumps.
- Camera always moves slightly even when idle.
- Panning/zooming transitions must use cubic easing (`Power4.easeInOut`) with a minimum duration of 2.5 seconds.
- User manual controls must override drift smoothly and resume drift after 5 seconds of inactivity.

---

### Brain Surface

#### Universe #1 Difference
Current Brain (Baseline)
↓ Static wireframes and semi-transparent meshes without biological animations.
Universe #1
↓ A living, breathing biological organism visual with heartbeat pulses and electrical waves travelling through the folds.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 129-152: child mesh material, wireframe geometry creation; Lines 457-461: core scale breathing)

#### Action
Extend

#### Reason
The current mesh has a simple sine wave scale on the inner core, but the outer surface mesh remains static, lacking biological visual fidelity.

#### Expected Result
- Add a periodic heartbeat pulse (periodic scale wave propagating from the center out to the vertices):
  $$Scale = 1.0 + \sin(uTime \times 2.2) \times 0.12$$
- Add electrical synapse flicker shaders to the folds wireframes.
- Interpolate outer mesh opacities (Layer 2) from `0.0` (fully transparent) to `0.04` dynamically.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- The whole mesh must visually contract and expand dynamically.
- Glowing heartbeat pulses must match the global clock ticks of the executive system.
- Shaders must render wireframe folds with additive blending (`THREE.AdditiveBlending`).

---

### Particle Engine

#### Universe #1 Difference
Current Brain (Baseline)
↓ Static colors (cyan/purple) with linear transforms and fixed sizes.
Universe #1
↓ State-driven particle stream speeds, dynamic scaling based on distance, and precise functional color assignments.

#### Current Status
✔ Existing

#### Existing Implementation
- [services/particlesSystem.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/particlesSystem.js) (Lines 71-86: default color buffer allocations; Lines 304-315: update loop)

#### Action
Extend

#### Reason
The current particle engine does not shift colors dynamically when the cognitive state machine enters states like Learning, Decision, or Prediction.

#### Expected Result
- Update particle color buffers dynamically depending on the active state:
  - **Thinking** ➔ Deep Purple (`#7C3AED`)
  - **Decision** ➔ Saturated Gold / Orange (`#FFD600` / `#FF9800`)
  - **Learning** ➔ Bio Green (`#00E676`)
  - **Prediction** ➔ Cyan / Cyber Blue (`#00E5FF`)
  - **Recovery** ➔ Soft Blue / White (`#93C5FD`)
- Add dynamic size attenuation (particles get larger when camera is closer, scaling from 200.0 to 400.0).

#### Files Expected To Change
- [services/particlesSystem.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/particlesSystem.js)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Particles must animate at 60 FPS during color transitions.
- Colors must morph smoothly over `1.5s` instead of snapping instantly.
- Size attenuation must be active to preserve density when zooming into nodes.

---

### Lighting

#### Universe #1 Difference
Current Brain (Baseline)
↓ Static spotlight pointing down with constant ambient values.
Universe #1
↓ Dynamically moving spotlights track user focus with state-driven color casts and smooth shadows.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 61-91: light setup)

#### Action
Modify

#### Reason
The light source does not track camera focus or reflect cognitive state color changes.

#### Expected Result
- Link spotlight coordinate target to the camera target coordinate dynamically.
- Shift spotlight color cast (e.g. crimson spotlight during `ERROR` state, soft green spotlight during `LEARNING` state).
- Maintain soft shadow mapping on the bottom floor grid.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Lights must update positions smoothly on every frame.
- Shadow maps must utilize PCFSoftShadowMap for premium gradient edges.

---

### Materials

#### Universe #1 Difference
Current Brain (Baseline)
↓ Standard opaque line/mesh materials.
Universe #1
↓ Glassmorphic materials, frosted refraction, volumetric noise fogs, and custom GLSL shader overlays.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 114-121: LineBasicMaterial; Lines 130-137: MeshBasicMaterial)
- [services/bubblesAnimation.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/bubblesAnimation.js) (Lines 52-58: MeshNormalMaterial)

#### Action
Modify

#### Reason
Current materials look flat and do not follow the Apple Vision Pro glassmorphism design system rules.

#### Expected Result
- Apply transmissive glass shader materials to the floating HUD panels:
  - Transmission: `0.9`
  - Roughness: `0.15`
  - Thickness: `1.2`
  - Index of Refraction (IOR): `1.5`
- Implement custom GLSL xRay shader materials with additive blending for outer node boundaries.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)
- [services/bubblesAnimation.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/bubblesAnimation.js)
- [shaders/xRay.vert](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/shaders/xRay.vert)
- [shaders/xRay.frag](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/shaders/xRay.frag)

#### Acceptance Criteria
- Faint wireframe overlays must fade in when camera distance changes.
- Translucency must look consistent on all viewport form factors.

---

### Color Psychology

#### Universe #1 Difference
Current Brain (Baseline)
↓ Hardcoded UI buttons and basic state colors.
Universe #1
↓ Harmonious HSL color templates representing precise emotional/cognitive weather.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 321-331: stateColorsHex; Lines 539-612: setCognitiveState color configs)

#### Action
Extend

#### Reason
Colors are stored as static constants and do not pulse or oscillate slightly during idle processes.

#### Expected Result
- Introduce micro-oscillations to colors in shaders to prevent static visuals:
  $$Color.r = Color.r + \sin(uTime \times 1.5) \times 0.05$$
- Match the interface styling to the current mood/emotion profile (Calm, Urgency, Discovery).

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)
- [services/particlesSystem.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/particlesSystem.js)

#### Acceptance Criteria
- Colors must be compliant with accessibility contrast standards.
- Transitions between color profiles must be lag-free.

---

### Brain States

#### Universe #1 Difference
Current Brain (Baseline)
↓ Standard string state updates mapping only to basic colors.
Universe #1
↓ Complete cinematic transitions, changing bloom intensities, rot speeds, and audio guides.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 535-674: setCognitiveState logic)

#### Action
Extend

#### Reason
Transitions between states only swap colors and speeds abruptly, without triggering visual narratives or soundscapes.

#### Expected Result
- Link the state changes to `this.bloomPass.intensity` (e.g. IDLE = 0.45, ERROR = 0.90, SLEEP = 0.08).
- Implement dynamic rotation speeds (`autoRotateSpeed`) inside the main loop for each state.
- Dispatch spatial audio cue loops when states transition.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Bloom transitions must be completely smooth.
- Error state must prompt an immediate red glow pulse.

---

### Demo Modes

#### Universe #1 Difference
Current Brain (Baseline)
↓ Static looping timeout sequence swapping memories.
Universe #1
↓ WWDC-style multi-act automated presentation script mapping complete cognitive pathways.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 222-268: startAutoDemo loops)

#### Action
Modify

#### Reason
The current demo loops simple intervals without showing realistic cognitive sequences (Observe -> Think -> Decide -> Execute).

#### Expected Result
- Restructure `startAutoDemo` to follow chronological Acts:
  - **Act 1: Boot** (Slow fade in, teal ascending particles)
  - **Act 2: Observe** (Cyan synapse streams)
  - **Act 3: Think** (Purple swirl orbit transitions)
  - **Act 4: Decide** (Orange shockwave ripples)
  - **Act 5: Learn** (Green concentric ripples)
  - **Act 6: Sleep** (Fade to deep slate blue)

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- The timeline must play continuously.
- User click events on states must interrupt the demo mode and switch target states gracefully.

---

### WOW Rules & Apple Vision Pro Style

#### Universe #1 Difference
Current Brain (Baseline)
↓ Basic canvas rendering with a black background and simple controls.
Universe #1
↓ High-fidelity glassmorphism, depth hierarchies, glowing indicators, and frosted borders.

#### Current Status
Partial

#### Existing Implementation
- [services/gui.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/gui.js) (UI controls)
- [index.html](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/index.html) (dashboard structure overlay)

#### Action
Extend

#### Reason
The current dashboard design looks like a simple 2D web app floating next to a canvas instead of a futuristic spatial console.

#### Expected Result
- Inject custom CSS properties for frosted glass panels:
  - `backdrop-filter: blur(20px) saturate(180%)`
  - `background: rgba(12, 2, 32, 0.6)`
  - `border: 1px solid rgba(255, 255, 255, 0.1)`
- Add subtle shadow glows using CSS filter properties.

#### Files Expected To Change
- [css/style.css](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/css/style.css)
- [index.html](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/index.html)

#### Acceptance Criteria
- Panels must look translucent over the rotating 3D canvas.
- Font styling must use a premium sans-serif typography like Inter or Outfit.

---

### "Reject UI If..." Rules
The AI visual code auditor must immediately reject pull requests if any of these conditions are met:
1. **Generic Charts**: Any standard 2D SaaS dashboard charts (flat bar charts, line graphs, grid lines) are forbidden on the core canvas.
2. **Static Background**: The background canvas is a solid color without noise overlays or depth fogs.
3. **Instant Camera Cuts**: The camera teleports between nodes instead of flying.
4. **Simplification of States**: Cognitive states (e.g. Thinking, predicting) are merged or deleted.
5. **Decoration-Only Particles**: Free-floating particles are added that do not bind to any node coordinate or memory stream.

---

## Existing Code Migration Rules

### Code Status Matrix
*   **Keep**: The core asset loader (`Loaders.js`), orbit controls setup, and memory data files (`memories.json`).
*   **Modify**: Camera update logic (`AbstractApplication.js`) to apply Perlin/sine drifts. Set state colors (`MainBrain.js`) to slide smoothly via lerping.
*   **Extend**: Particles updater (`particlesSystem.js`) to dynamically change scale based on camera distance, and add inner core spheres overlays.
*   **Replace**: The auto-demo sequence (`MainBrain.js`) with the chronological Act-driven storytelling loops.
*   **Remove**: Hardcoded static white colors from the brain surface and point clouds.

### Expected Visual Result
The brain must render as a highly organic, volumetric, dark-glowing particle node network that reacts visually to the active state. When idle, it should breathe slowly. When executing commands, light sweeps must travel along the connection fibers.

### Acceptance Criteria
- Visual frame rates must not drop below 60 FPS.
- Standard ESLint validations and TypeScript configurations must pass successfully.
- WebGL draw call budget must remain under 80 per frame.
- Core Python cognitive engines must remain untouched and completely frozen.
