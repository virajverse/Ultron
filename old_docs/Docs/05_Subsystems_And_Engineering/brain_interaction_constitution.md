# Document 02 — Universe #1 Brain Interaction Constitution Spec (Version 1.0)

## UNIVERSE #1 GOLDEN RULE
Every visual element must represent an actual cognitive process. Nothing may exist only for decoration. Every color, every animation, every particle, every glow, every movement, every sound, and every camera motion must correspond to a real runtime state, brain subsystem, or cognitive event.

---

## Interaction Hierarchy
User inputs drive progressive depth immersion stages:
```
Hover (Subsystem Highlight)
  └── Inspect (HUD Panel Detail Swaps)
        └── Select (Left-Click Focal Lock)
              └── Focus (Depth of Field Target)
                    └── Dive (Double-Click Portal Entrance)
                          └── Explore (Internal Pipeline Rendering)
                                └── Interact (Active Tuning via Leva GUI)
                                      └── Execute (Event Dispatch to Adapter)
                                            └── Return (ESC Zoom Out to Overview)
```

---

## Brain Navigation Rules
1. **Never Teleport**: Instant camera coordinate updates are forbidden. Every movement must slide smoothly along transitional curves.
2. **Always Fly**: Smooth camera travel through the volumetric space must be used.
3. **Never Instantly Appear**: Newly rendered nodes or elements must fade in (`opacity` transition over `1.5s` minimum).
4. **Always Transition**: Swapping screens must morph mesh shapes or fly through connections.
5. **Every Zoom Tells a Story**: Zooming closer must fade the outer cortical mesh layers to reveal inner particle paths.

---

## Behavioral Features Spec

### Zoom Levels

#### Universe #1 Difference
Current Brain (Baseline)
↓ Static camera distances with fixed point and line opacity.
Universe #1
↓ Distance-aware camera transparency mapping. Fades outer geometries to reveal core networks as camera approaches.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 405-408: distance calculation and line opacity interpolation)

#### Action
Extend

#### Reason
Current code only scales the opacity of the lines (`brainLines`). It does not dynamically adjust particle sizes or fade the outer solid mesh as the camera zooms in.

#### Expected Result
- Calculate distance dynamically:
  $$Distance = \text{Camera.position.distanceTo}(0, 0, 0)$$
- As camera zooms closer than `380` units, scale the outer brain mesh opacity from `0.04` to `0.0` and the wireframe folds opacity from `0.35` to `0.05`.
- Dynamically scale particle sizes upwards to keep the system dense at high zooms.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)
- [services/particlesSystem.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/particlesSystem.js)

#### Acceptance Criteria
- Fading must be linear and flicker-free.
- Internal core spheres must become clearly visible when zooming past the outer shell.

---

### Hover

#### Universe #1 Difference
Current Brain (Baseline)
↓ Simple mouse coordinates tracking. Raycasting changes colors instantly.
Universe #1
↓ Smooth color lerping on wireframe meshes and glowing boundary highlights on hover.

#### Current Status
✔ Existing

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 31-33: mouse event listeners; Lines 440-455: Raycasting for hover on meshes)

#### Action
Extend

#### Reason
Hovering currently highlights the entire wireframe in a single color instead of isolating the specific region or lobe coordinate hovered.

#### Expected Result
- Perform regional raycasting: determine which specific child mesh (representing a lobe) is intersected.
- Lerp the color of only the hovered lobe wireframe (e.g. from faint blue-grey `#2A3D55` to neon cyan `#00E5FF`).
- Update a hover state variable to change the cursor status on the HTML overlay.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Regional highlight must activate within `150ms`.
- Unhovering must restore baseline colors over `0.5s` using linear interpolation.

---

### Click

#### Universe #1 Difference
Current Brain (Baseline)
↓ Clicking does not select nodes or lock target views.
Universe #1
↓ Target locking: camera locks focal coordinates onto clicked nodes and opens the corresponding HUD inspector.

#### Current Status
Partial

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 333-353: click actions on state HTML buttons)

#### Action
Modify

#### Reason
Mouse clicking on the 3D canvas is not connected to node selection, meaning users cannot target specific memory clusters or lobe sectors.

#### Expected Result
- Add canvas click handler with raycasting targeting individual subsystem clusters.
- Lock camera target onto the selected cluster coordinate.
- Display subsystem detailed metrics on the Right Frame HUD Inspector.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Click selection must trigger a subtle camera focus update (adjusting depth of field / bokeh effect).
- Right-clicking empty space must clear selections.

---

### Double Click

#### Universe #1 Difference
Current Brain (Baseline)
↓ Double click triggers standard browser zoom or does nothing.
Universe #1
↓ Interactive "Dive": double-clicking a node triggers a volumetric camera zoom directly inside the node portal.

#### Current Status
Missing

#### Existing Implementation
- None in [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Action
Extend

#### Reason
No immersive node navigation is currently possible, violating the Universe #1 Interactive Hierarchy.

#### Expected Result
- Bind `dblclick` event listener to canvas.
- Identify targeted node cluster and trigger an intro zoom transition using GSAP:
  ```javascript
  TweenMax.to(this.camera.position, 2.5, { x: node.x, y: node.y, z: node.z + 50, ease: Power4.easeInOut });
  ```
- Swap active HUD to show inner subsystem pipeline coordinates.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Camera must not collide with or pass inside solid mesh geometries without fading them out first.
- Re-entering the node must launch the respective internal monitor views.

---

### Hold

#### Universe #1 Difference
Current Brain (Baseline)
↓ Hold click triggers standard drag rotation only.
Universe #1
↓ Focus hold: holding click on a node accumulates energy visual particles into the node center.

#### Current Status
Missing

#### Existing Implementation
- None

#### Action
Extend

#### Reason
Holding is not utilized for any interaction, lacking futuristic control indicators.

#### Expected Result
- Bind `mousedown` and `mouseup` chronometers to measure click hold duration.
- If held > 1s, trigger an implosion particle effect (reverse ripple) pulling free-floating particles into the targeted node cluster coordinate.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)
- [services/particlesSystem.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/services/particlesSystem.js)

#### Acceptance Criteria
- Accumulating particles must stop and dissipate once mouse is released.

---

### Drag

#### Universe #1 Difference
Current Brain (Baseline)
↓ Free 3D orbit dragging.
Universe #1
↓ Smooth constrained drag rotation with camera inertia controls.

#### Current Status
✔ Existing

#### Existing Implementation
- [views/AbstractApplication.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/views/AbstractApplication.js) (orbit controls setup)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (orbit updating)

#### Action
Keep

#### Reason
Current OrbitControls dragging behaves fine, but needs boundary limits to prevent camera from flipping upside down.

#### Expected Result
- Restrict OrbitControls vertical angles:
  `this.orbitControls.minPolarAngle = Math.PI / 6;`
  `this.orbitControls.maxPolarAngle = Math.PI * 5 / 6;`
- Maintain high inertia damping (`enableDamping = true`, `dampingFactor = 0.05`).

#### Files Expected To Change
- [views/AbstractApplication.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/views/AbstractApplication.js)

#### Acceptance Criteria
- Rotating the model must feel fluid without lag or sudden flips.

---

### ESC

#### Universe #1 Difference
Current Brain (Baseline)
↓ Keyboard inputs are not monitored.
Universe #1
↓ Escape key instantly triggers navigation backup: zooms camera back to overview coordinates and deselects nodes.

#### Current Status
Missing

#### Existing Implementation
- None

#### Action
Extend

#### Reason
Users have no quick way to back out of deep node dives, breaking continuous navigation.

#### Expected Result
- Bind global `keydown` event. On `Escape` trigger:
  - Reset camera position to default coordinates `(0, 0, 380)` over 2.0s using GSAP.
  - Reset focal targets to model center.
  - Clear selected state variables.

#### Files Expected To Change
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- ESC action must immediately cancel any active sub-zooms or timeline replays.

---

### Lobe Rules
Functional software subsystems are mapped to visual coordinates representing physical lobes of the brain:

| Physical Lobe | Software Subsystem | Python Backend Path | Mesh Target Region |
| :--- | :--- | :--- | :--- |
| **Frontal Lobe** | Executive, Decision & Planning | `systems/executive/` <br> `systems/decision/` | Front-upper coordinates |
| **Temporal Lobe** | Memory (LTM, STM) | `systems/long_term_memory/` | Lower-middle mesh segments |
| **Occipital Lobe** | Perception System | `systems/perception/` | Back-lower coordinates |
| **Parietal Lobe** | Attention Coordination | `systems/attention/` | Top-back mesh segments |
| **Cerebellum** | Device Adapters & Actuators | `systems/executive/device_adapters.py` | Bottom-most cerebellum clusters |
| **Brainstem** | Clock, Tick Schedule, Lifecycle | `systems/executive/clock.py` | Stem-bottom nodes |

---

### HUD Rules
The screen workspace is strictly divided into structural quadrants to prevent flat, cluttered layouts:
1. **Top Frame**: Header showing global consciousness levels (Awareness, Stress, energy) and active state clock ticks.
2. **Left Frame**: Primary navigation tree, command console shell, and search inputs.
3. **Center Canvas**: Interactive 3D WebGL renderer hosting the organic brain model.
4. **Right Frame**: Detailed Subsystem inspector panels showing variable weights, data schema properties, and error logs.
5. **Bottom Frame**: Chronological scrubber timeline showing scheduling queues and websocket event traffic logs.

---

### Timeline

#### Universe #1 Difference
Current Brain (Baseline)
↓ No timeline or historical playback controls exist.
Universe #1
↓ Immersive history travel scrubber allowing users to step backward or forward through past scheduler ticks.

#### Current Status
Missing

#### Existing Implementation
- None

#### Action
Extend

#### Reason
Historical audit states cannot be reviewed visually.

#### Expected Result
- Render a interactive scrubber bar in the Bottom Frame HUD.
- Maintain historical state snapshots array in memory.
- Swapping timeline index loads visual states (colors, selected nodes, active pathways) of that tick.

#### Files Expected To Change
- [index.html](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/index.html)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Scrubber must sync dynamically with playback speeds.
- Core Python execution engine remains completely frozen (we only scrub mock visualization frame buffers).

---

### Realtime Toggle

#### Universe #1 Difference
Current Brain (Baseline)
↓ Runs a continuous loop simulating active transitions.
Universe #1
↓ Interactive toggle: Switch between Realtime Event Bus stream feed and Simulation Playback.

#### Current Status
Partial

#### Existing Implementation
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js) (Lines 317-353: HTML state triggers)

#### Action
Extend

#### Reason
No switch exists to bind the visualization directly to the runtime websocket event feeds.

#### Expected Result
- Add a "REALTIME" toggle button on the Top Frame.
- When toggled OFF, load the deterministic timeline player (demo mode).
- When toggled ON, listen to backend websocket feeds to trigger flashes, color changes, and zooms.

#### Files Expected To Change
- [index.html](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/index.html)
- [MainBrain.js](file:///e:/Taliyo%20Tech/VirajVerse/Brain_Mind/3dbrain/src/js/MainBrain.js)

#### Acceptance Criteria
- Swapping modes must clear active buffer streams.
- Core python execution states are never mutated by toggle actions.

---

## Existing Code Migration Rules

### Code Status Matrix
*   **Keep**: The standard mouse location trackers, raycaster variable initializations, and coordinate helpers.
*   **Modify**: Raycasting loop in `MainBrain.js` to support multi-mesh regional checks and specific lobe outlines.
*   **Extend**: Canvas click listeners to lock camera views onto targeted coordinates.
*   **Replace**: The hardcoded HTML control panel buttons with spatial quadrant containers.
*   **Remove**: Any direct state mutations targeting the backend.

### Expected Visual Result
Clicking or hovering on lobes must immediately fire coordinate target cameras and light updates, fading adjacent nodes to prioritize visibility. The screen must layout HUD frames clearly around the center canvas.

### Acceptance Criteria
- All interactions must perform without UI lag (input lag < 50ms).
- Handheld camera drift must stay active during manual zooms.
- Core backend freezes must remain completely protected.
