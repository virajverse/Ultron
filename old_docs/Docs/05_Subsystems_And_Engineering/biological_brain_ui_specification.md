# Universe #1 Brain: Telemetry-Driven Biological Digital Twin Specification
# Brain UI Version: 3.0.0
# Generated From: Full Backend AST Deep Scan & Runtime Telemetry Audit
# Revision: 003
# Generated Date: 2026-07-04T06:16:00Z
# Compatibility: Frozen Backend Commit Ref (U1-P8-GOAL)

---

# 1. Architecture Summary

The **Universe #1 Brain** is a frozen, event-driven cognitive architecture structured around the 16-stage Canonical Cognitive Cycle. It functions as a thin structural shell (`Brain` class) orchestrating permanent continuity (`Self` class), conscious activation contexts (`Mind` class), and independent subsystems (implementing `ICognitiveSystem`). 

Orchestrated by the **Executive Subsystem**, the runtime schedules task execution through thread pools (`ThreadPoolExecutor`), propagates signals via a pub/sub `EventBus`, and enforces health and architectural constraints. 

In this specification, we translate this software architecture and its live execution telemetry into an absolute biological digital twin:
- **Subsystems** map to **Cortical Lobes/Cortices**.
- **Classes** map to **Neuron Clusters and Cortical Columns**.
- **Methods** map to **Specific Neural Circuits**.
- **Method Invocations** map to **Synaptic Action Potentials**.
- **Queues/Event Channels** map to **White Matter Tracts (Fiber Pathways)**.
- **Thread Pools & Schedulers** map to **Thalamic Pacemaker Cells & Rhythmic EEG Oscillations**.
- **States & Transitions** map to **Membrane Depolarization & Hyperpolarization states**.
- **File/DB Operations** map to **Long-Term Potentiation (LTP) consolidation**.
- **Runtime CPU, RAM, Latencies, & Frequencies** map directly to **Visual parameters (Brightness, Particle Velocity, Fiber Thickness, & Glitch Jitters)**.

---

# 2. Subsystem $\rightarrow$ Cortex Mapping

```
                                     +------------------------------------------+
                                     |                EXECUTIVE                  |
                                     |      Dorsolateral Prefrontal Cortex      |
                                     |                (dlPFC)                   |
                                     +--------------------+---------------------+
                                                          |
                                      +-------------------+--------------------+
                                      |                                        |
                           +----------▼-----------+                +-----------▼----------+
                           |      GOAL SYSTEM     |                |     VALUE SYSTEM     |
                           |  Anterior Cingulate  |                | Ventromedial Prefront.|
                           |     Cortex (ACC)     |                |    Cortex (vmPFC)    |
                           +----------+-----------+                +-----------+----------+
                                      |                                        |
                                      +-------------------+--------------------+
                                                          |
                                                          ▼
+-----------------------+                    +------------▼------------+                    +-----------------------+
|      PERCEPTION       |                    |     ATTENTION SYSTEM    |                    |     WORKING MEMORY    |
|   Occipital Lobe &    |====================> Posterior Parietal &    |====================> Frontoparietal Control|
|  Sensory Cortices (V1)|  (Afferent Tract)  |  Pulvinar Nucleus (LGN) |  (Thalamic Tract)  |  Workspace Network    |
+-----------------------+                    +------------+------------+                    +-----------+-----------+
                                                          |                                             |
                                                          |                                             |
                                            +-------------+-------------+                               |
                                            |                           |                               |
                                   +--------▼--------+         +--------▼--------+                      |
                                   | LONG TERM MEM.  |         |   WORLD MODEL   |                      |
                                   |  Hippocampus &  |         | Temporal-Pariet.|                      |
                                   |Entorhinal Cortex|         |TPO Assoc. Cortex|                      |
                                   +--------+--------+         +--------+--------+                      |
                                            |                           |                               |
                                            +-------------+-------------+                               |
                                                          |                                             |
                                                          ▼                                             |
                                                 +--------▼--------+                                    |
                                                 |   PREDICTION    |                                    |
                                                 | Orbitofrontal & |<-----------------------------------+
                                                 | Ventrolateral PC|      (Prospective Association)
                                                 +--------+--------+
                                                          |
                                                          ▼
                                                 +--------▼--------+
                                                 |    LEARNING     |
                                                 |Striatum & Ventr.|
                                                 |Tegmental (VTA)  |
                                                 +--------+--------+
                                                          |
                                                          ▼
                                                 +--------▼--------+
                                                 |    LANGUAGE     |
                                                 |Broca's/Wernicke |
                                                 |Semantic Cortices|
                                                 +--------+--------+
                                                          |
                                                          ▼
                                                 +--------▼--------+
                                                 | MOTOR & ADAPTERS|
                                                 |Cerebellum/Motor |
                                                 |     Cortex      |
                                                 +-----------------+
```

---

# 3. Class $\rightarrow$ Neuron Cluster Map

Every class in the backend defines a specialized cell population or cortical column:

| Class Name | Subsystem | Biological Structure | Visual Cell Metaphor & Mesh Coordinates |
| --- | --- | --- | --- |
| `Brain` | Root | Cerebrum Facade | The outer meninges and primary coordinate bounds. |
| `Mind` | Root | Thalamocortical Loop Generator | Midline Thalamus (`0, 0, -10`). Translucent shifting sphere. |
| `Self` | Root | Medial Prefrontal Continuity Hub | Anterior Medial PFC (`0, 60, 20`). Cryptographic golden core. |
| `Executive` | `executive` | Dorsolateral PFC (dlPFC) | Right dlPFC (`35, 45, 30`). Luminous dense cluster. |
| `Scheduler` | `executive` | Striatal Pacemaker Neurons | Caudate Nucleus (`15, 10, -5`). Pulsing coordinate clock. |
| `Arbitrator` | `executive` | Subthalamic Gating Nucleus | Subthalamic Nucleus (`5, -15, -10`). Inhibitory ring. |
| `DecisionEngine` | `executive` | Premotor Gating Columns | Supplementary Motor Area (`0, 30, 45`). Action selector. |
| `Validator` | `executive` | Pre-Supplementary Motor Area | Pre-SMA Area (`0, 40, 40`). Red/Green validation grid. |
| `EventBus` | `executive` | Superior Longitudinal Fasciculus | Corona Radiata fiber tract. Luminous pipeline. |
| `LifecycleManager` | `executive` | Reticular Activating System (RAS) | Brainstem pons (`0, -50, -40`). Global frequency controller. |
| `GlobalClock` | `executive` | Suprachiasmatic Pacemaker | SCN Hypothalamus (`0, -10, -25`). Alpha rhythm oscillator. |
| `GlobalResourceManager` | `executive` | Hypothalamic Metabolic Sensor | Hypothalamus (`0, -5, -20`). Cell sizing bounds. |
| `PerceptionSystem` | `perception` | Primary Visual Cortex (V1) | Calcarine Sulcus Occipital Lobe (`-10, -80, 5`). |
| `SensorRegistry` | `perception` | Sensory Ganglion Relay | Thalamic Sensory Nuclei (`-15, -20, -5`). |
| `ReadingEventBus` | `perception` | Sensory Afferent Path | Geniculocalcarine tract (Optic Radiation). |
| `AttentionSystem` | `attention` | Temporoparietal Junction (TPJ) | Left Parietal Cortex (`-30, -40, 40`). Focus beam emitter. |
| `WorkingMemorySystem`| `working_memory` | Frontoparietal Workspace Hub | Left dlPFC (`-35, 45, 30`). Grid matrix of 3D slots. |
| `ReferenceRegistry` | `working_memory` | Frontal Pole Retrieval Array | Anterior Frontal Pole (`-5, 65, 0`). Luminous labels. |
| `CapacityPolicyManager`| `working_memory` | Inhibitory GABAergic Interneurons| Local dlPFC interneuron mesh. Eviction wave. |
| `DecayProcessor` | `working_memory` | Dendritic Leakage Channel | Synapse decay loops (fading glows). |
| `LongTermMemorySystem`| `long_term_memory` | Dentate Gyrus (Hippocampus) | Deep Temporal Lobe (`-25, -25, -20`). Purple voxel cluster. |
| `WorldModelSystem` | `world_model` | Parieto-Temporal Association Cortex| Parietotemporal Junction (`30, -50, 15`). Graph node mesh. |
| `ConflictResolver` | `world_model` | Dorsal ACC | Anterior Insula / dACC (`10, 30, 20`). Conflict grid. |
| `PredictionSystem` | `prediction` | Orbitofrontal Cortex (OFC) | Medial OFC (`0, 50, -15`). Branching probability tree. |
| `GoalSystem` | `goal` | Anterior Cingulate Cortex (ACC) | ACC medial wall (`0, 25, 25`). Nested branch columns. |
| `ValueSystem` | `value` | Ventromedial PFC (vmPFC) | Basal vmPFC (`0, 50, -5`). Value priority heatmap. |
| `LearningSystem` | `learning` | Ventral Tegmental Area (VTA) | Midbrain VTA (`0, -25, -25`). Dopamine particle pump. |
| `IdentitySystem` | `identity` | Posterior Cingulate Cortex (PCC) | PCC midline (`0, -35, 25`). Self-reference core ring. |
| `LanguageSystem` | `language` | Broca's & Wernicke's Network | Left Lateral Temporal (`-45, -15, -10`). Syntax tree. |
| `DeviceAdapters` | `executive` | Primary Motor Cortex (M1) | Precentral Gyrus (`0, -10, 55`). Outbound motor tracts. |

---

# 4. Function $\rightarrow$ Neuron Mapping

Every class method behaves as a dedicated neural circuit, firing action potentials when executed:

### I. Executive Subsystem Circuits (dlPFC)
- `Executive.orchestrate_cycle()` $\rightarrow$ **Canonical Activation Loop**: Triggers sequential depolarization wave from Occipital $\rightarrow$ Parietal $\rightarrow$ dlPFC $\rightarrow$ ACC $\rightarrow$ vmPFC $\rightarrow$ SMA $\rightarrow$ Motor Cortex.
- `Executive.process_post_action()` $\rightarrow$ **Consolidation Loop**: Triggers post-action striatal dopamine wave, propagating to Hippocampus, TPO Cortex, and PCC.
- `Executive.export_decision()` $\rightarrow$ **Action Efferent Tract**: Fires motor commands down corticospinal fibers to target adapters.
- `Scheduler.execute_parallel()` $\rightarrow$ **Striatal Divergence Pathways**: Splits input wave into parallel fiber paths (Memory recall & Prediction simulation running in parallel).
- `Arbitrator.arbitrate()` $\rightarrow$ **GABAergic Gating Circuit**: Suppresses non-priority signals, allowing only the prioritized intent to pass.
- `DecisionEngine.generate_candidates()` $\rightarrow$ **Premotor Arborization**: Generates localized dendrite branches for action selection.
- `Validator.validate_decision()` $\rightarrow$ **Polarized Volumetric Filter**: Evaluates candidate nodes against safety constraints.
- `EventBus.publish()` $\rightarrow$ **Fasciculus Transmission**: Fires visual photon packets down the white matter tract pipeline.
- `LifecycleManager.transition_to()` $\rightarrow$ **Arousal Depolarization Wave**: Floods the network with Teal (BOOTING), Cyan (READY), Cyber Blue (THINKING), or Crimson (ERROR) color sweeps.
- `GlobalClock.tick_logical()` $\rightarrow$ **Pacemaker Synaptic Spike**: Emits a periodic electrical wave from the SCN coordinate outward across all regions.

### II. Perception Circuits (Sensory Occipital)
- `PerceptionSystem.perceive()` $\rightarrow$ **Sensory Transduction Circuit**: Converts incoming external text/payload packets into glowing representation spheres in the Occipital Lobe.
- `PerceptionSystem.understand()` $\rightarrow$ **Occipitotemporal Semantic Relay**: Matches representation shapes to categorical memory templates.
- `SensorRegistry.register()` $\rightarrow$ **Afferent Synapse Recruitment**: Spawns a physical green connection curve from the motor hub to the sensory registry.

### III. Attention Circuits (Parietal Gating)
- `AttentionSystem.focus()` $\rightarrow$ **Pulvinar Spotlight Projection**: Projects a high-intensity golden cone overlay from the thalamus onto targeted sensory representations.

### IV. Working Memory Circuits (Frontoparietal Workspace)
- `WorkingMemorySystem.update_state()` $\rightarrow$ **Workspace Loading Wave**: Fades out old workspace slot nodes and recruits new focused nodes into the active grid.
- `CapacityPolicyManager.evict_least_active()` $\rightarrow$ **Workspace Pruning Wave**: Sends an inhibitory red ripple that evicts the lowest glowing node slots from the workspace grid.
- `DecayProcessor.decay()` $\rightarrow$ **Passive Leaky Current**: Gradually decreases the opacity and glow size of attention weights on active slots.

### V. Long-Term Memory Circuits (Dentate Hippocampus)
- `LongTermMemorySystem.retrieve()` $\rightarrow$ **Hippocampal Recall Circuit**: Performs a local vector search in the memory nucleus, drawing purple nodes into the workspace.
- `LongTermMemorySystem.store()` $\rightarrow$ **Long-Term Potentiation (LTP)**: Strengthens synaptic links by creating new permanent purple spheres and thickening connections.

### VI. World Model Circuits (TPO Association Cortex)
- `WorldModelSystem.synchronize()` $\rightarrow$ **Reality Mapping Integration**: Integrates the sensory understanding representation with the existing belief graph nodes.
- `WorldModelSystem.update()` $\rightarrow$ **Belief Revision Cascade**: Updates weights and truth states in the belief network.
- `ConflictResolver.resolve()` $\rightarrow$ **Belief Synthesis Gating**: Reconciles conflicting belief nodes based on truth parameters, flashing unresolved conflicts in red before pruning.

### VII. Prediction Circuits (OFC Simulation)
- `PredictionSystem.predict()` $\rightarrow$ **Forward Projection Arborization**: Projects blue branching lines representing simulated future states.

### VIII. Goal Circuits (ACC Motivational Area)
- `GoalSystem.evaluate_goals()` $\rightarrow$ **ACC Goal Progression Circuit**: Calculates progress percentages and reweighs active goals, rendering completed goals as success pulses.

### IX. Value Circuits (vmPFC Prioritization)
- `ValueSystem.evaluate_values()` $\rightarrow$ **Utility Summation Circuit**: Aggregates benefits, costs, risks, and safety scores to establish prioritized action intents.

### X. Learning Circuits (Striatal Reward Area)
- `LearningSystem.process_feedback()` $\rightarrow$ **Dopaminergic Reinforcement Wave**: Compares prediction outcomes with reality, triggering a green dopamine ripple that adjusts synaptic weights.

### XI. Identity Circuits (DMN Self Continuity)
- `IdentitySystem.audit_decision()` $\rightarrow$ **Ego Integrity Gating**: Audits the selected action against core identity rules. Bypasses violation choices by enforcing an 'idle' fallback action.
- `IdentitySystem.verify_and_update()` $\rightarrow$ **Self-Continuity Consolidation**: Solidifies learning events into the core identity signature registry.

### XII. Language Circuits (Broca's / Wernicke's)
- `LanguageSystem.execute()` $\rightarrow$ **Semantic Syntax Assembly**: Translates intent nodes into text sequences, rendering formatted token strings in the output terminal.

---

# 5. Thread $\rightarrow$ Signal Flow & Pacemaker Rhythms

The backend uses a multi-threaded execution model via `ThreadPoolExecutor`. This is visualized using biological pacemaker systems:

```
[PACEMAKER CLOCK]
SCN / GlobalClock
Logical Tick
  │
  ▼ (EEG Oscillations)
+-------------------------------------------------------------+
| Alpha Oscillation (8-12 Hz)   : Executive cycle ticks       |
| Theta Oscillation (4-7 Hz)    : Memory search & consolidation|
| Gamma Oscillation (30-100 Hz) : Active reasoning workspace |
+-------------------------------------------------------------+
  │
  ▼ (Thread Pools Dispatch)
+-------------------------------------------------------------+
| ThreadPoolExecutor (max_workers=2)                          |
|   -> Left Pathway: Hippocampal Retrieval Circuit (LTM)      |
|   -> Right Pathway: OFC Branching Projection (Prediction)    |
+-------------------------------------------------------------+
  │
  ▼ (Background Watchdog)
+-------------------------------------------------------------+
| Watchdog Thread                                             |
|   -> Cardiac Cardiac Rhythm (Heartbeat checks)              |
|   -> Circuit Breaker tripping (OPEN/CLOSED gating)          |
+-------------------------------------------------------------+
```

1. **SCN Clock Pace**: The `GlobalClock` class behaves as the biological **Suprachiasmatic Nucleus (SCN)**. Its ticks trigger Alpha waves (8-12 Hz) that synchronize calculations across all regions.
2. **Parallel Processing**: When `Scheduler.execute_parallel()` is called, two separate fiber pathways in the **Corona Radiata** light up:
   - **Left Pathway**: The Hippocampal Retrieval Circuit (processing the `retrieve` task).
   - **Right Pathway**: The OFC Branching Projection (processing the `predict` task).
3. **watchdog Arousal**: The background watchdog thread acts as a cardiac heartbeat monitor. If a subsystem fails or times out, the watchdog trips the regional **Circuit Breaker** (visualized as a synaptic block). The local region shifts from a cyan glow to a red flashing outline (OPEN), bypassing calculations and rendering fallback outputs.

---

# 6. Queue $\rightarrow$ White Matter Tract Mapping

Data transmission between subsystems is routed through distinct fiber pathways (Fasciculi) rather than generic UI pipelines:

```
                                  [CORPUS CALLOSUM]
                          EventBus Main Highway (Executive)
                                    /           \
                                   /             \
                                  ▼               ▼
      [OPTIC RADIATION]                               [CINGULUM TRACT]
     ReadingEventBus Channel                       Goal Prioritization Channel
(Perception Ingress to Workspace)                    (ACC to vmPFC Value Hub)
```

- **The Corpus Callosum (Main EventBus Highway)**: Renders as a thick, arched bundle of fibers spanning the left and right hemispheres. Firing `EventBus.publish()` sends glowing action potential packets along these fibers.
- **The Optic Radiation (ReadingEventBus Channel)**: Connects the Occipital perception nodes to the Frontoparietal Workspace grid.
- **The Cingulum Tract (Goal/Value Integration Channel)**: Connects the ACC Goal Registry directly to the vmPFC Value Hub, facilitating goal-priority weighting.
- **Fasciculus Solitarius (Outbound Command Queue)**: Routes action commands from the SMA validator directly to the motor cerebellum.

---

# 7. Memory $\rightarrow$ Hippocampus & LTP Consolidation

The database read/write processes represent biological memory consolidation via **Long-Term Potentiation (LTP)**:

```
[Workspace Workspace]
Frontoparietal Grid
  │
  ▼ (SQLite Write / Store Event)
[Entorhinal Cortex Relay]
Synaptic Ingress Path
  │
  ▼ (High-Frequency Pulse)
[CA3 / Dentate Gyrus Nuclei]
Long-Term Potentiation (LTP)
  │
  ▼
[Cerebral Neocortex]
Consolidated permanent nodes (thickened connection rings)
```

1. **The Ingress Wave**: Triggering `LongTermMemorySystem.store()` fires a high-frequency pulse from the workspace down into the Hippocampus.
2. **LTP Visualization**: The target memory location flashes with green glowing ring ripples.
3. **Consolidation**: The connection line between the nodes thickens, and the target node's scale increases permanently to represent structural synaptic reinforcement.

---

# 8. Decision $\rightarrow$ Frontal Cortex Executive Circle

The selection of actions in `DecisionEngine` and validation in `Validator` represents the prefrontal action-selection pathway:

```
              [PREFRONTAL INTENT]
               Prioritized Intent
                       │
                       ▼
            [BASAL GANGLIA FILTER]
              Arbitrator Gate
                       │
                       ▼ (Selected Candidate)
             [PREMOTOR SELECTION]
            DecisionEngine Generator
                       │
                       ▼
               [SMA POLICY AUDIT]
                Validator Screen
                       │
                       ▼ (Approved Decision)
             [IDENTITY COMPLIANCE]
             Identity Audit Check
                       │
                       ▼
             [MOTOR COMM. DESPATCH]
             Device Action Command
```

- **Basal Ganglia Filter**: Intent candidates enter the Basal Ganglia. Non-viable candidates are hyperpolarized (faded out), while the winning candidate is depolarized.
- **SMA Policy Audit**: The winner passes through the Supplementary Motor Area (SMA) validation gate. A checkmark flashes green if validated, or red if blocked.
- **Ego Audit**: The validated decision undergoes a final check in the DMN self-continuity circuit. If cleared, the action potential passes to the motor cortex.

---

# 9. Attention $\rightarrow$ Attention Network

The Attention System maps directly to the dorsal and ventral attention networks:

- **Spotlight Shader**: Uses a custom volumetric shader projecting a golden coordinate beacon from the TPJ/Pulvinar area onto workspace reference targets.
- **Dendritic Decay**: Represents `DecayProcessor.decay()`. Focused nodes that do not receive new updates undergo gradual attention decay, turning from bright yellow to transparent purple.

---

# 10. Planning $\rightarrow$ Executive Cortex (ACC/dlPFC)

The creation of goals and prediction models maps to the planning circuits of the PFC:

- **ACC Goal Trees**: Displays the `GoalHierarchy` as a 3D dendritic tree. Active goals glow orange, completed goals emit green success rings, and expired goals branch off into decaying red fragments.
- **OFC Predictor Branches**: Renders prospective simulation trees. The thickness of the branches represents prediction confidence scores.

---

# 11. Learning $\rightarrow$ Plasticity Network

The adaptation processes map to synaptic plasticity:

- **Dopamine Wave**: Processing feedback triggers a dopamine release animation. The striatum releases green particles that flow outward along synaptic lines, adjusting connection strengths based on confidence updates.

---

# 12. Identity $\rightarrow$ Default Mode Network

The identity maintenance system maps to the Default Mode Network (DMN):

- **Self-Continuity Loop**: The DMN loop (connecting PCC, medial PFC, and angular gyrus) pulses with a golden baseline current.
- **Ego Protection Gate**: When `IdentitySystem.audit_decision()` blocks a decision, the DMN loop flashes red, intercepts the action potential, and replaces the command with a safe 'idle' state.

---

# 13. State $\rightarrow$ Membrane Potential Activation Mappings

System states and mind context states map to neural membrane potential parameters:

| state / Enum | Biological State | Membrane Potential | UI Theme Color | Particle Speed & Jitter |
| --- | --- | --- | --- | --- |
| `BOOTING` | Arousal / Awakening | Depolarizing (-70mV to -50mV) | Teal / White | Slow ascending (1.0m/s) |
| `READY` | Resting Potential | Rest Potential (-70mV) | Cyan / Gray | Steady breathing (1.2m/s) |
| `RUNNING` / `THINKING` | Active Processing | High frequency firing (30Hz) | Cyber Blue | Swirling orbits (3.5m/s) |
| `REASONING` | Focused Reasoning | Gamma Band locking (40Hz) | Deep Purple | Branching streams (4.0m/s) |
| `PLANNING` | Goal Evaluation | ACC Theta lock (6Hz) | Golden Yellow | Cluster alignment (2.5m/s) |
| `LEARNING` | Synaptic Plasticity | Long-Term Potentiation (LTP) | Bio-Feedback Green| Expanding ring waves (2.0m/s)|
| `RECOVERY` | Synaptic Rescaling | Hyperpolarizing (-80mV) | Emerald Green | Concentric recovery flow |
| `DEGRADED` | Synaptic Fatigue | Depolarization Block | Orange / Amber | Erratic jitter (5.0m/s) |
| `ERROR` | Seizure / Out of Sync | Spreading Depolarization | Crimson Red | Fragmented explosion (8.0m/s) |

---

# 16. Telemetry $\rightarrow$ Dynamic Biological Mapping Rules

To function as a true live digital twin, visual styles must scale based on the live runtime JSON telemetry stream from the backend. The rendering engine maps telemetry values using these concrete formulas:

```
[TELEMETRY MONITOR] ─── (Real-time Metrics) ───► [BIOLOGICAL SHADER INTERFACE]
                                                        │
         ┌──────────────────────────────────────────────┼──────────────────────────────────────────────┐
         ▼                                              ▼                                              ▼
   [Spike Frequency]                              [Latency delay]                                [Queue Depth]
   Invocations -> Hz                            Milliseconds -> Velocity                         Task Count -> thickness
  F_Hz = clamp(1.0 +                             V_mps = clamp(150.0 *                         D_mm = clamp(0.5 +
  (Count/10.0)*15.0, 1, 50)                      (1000/Latency), 10, 160)                       (Queue/10.0)*2.5, 0.5, 4)
```

### I. Firing Frequency (F_Hz) $\rightarrow$ Neuron Activation
- **Formula**: For each neuron cluster, the firing rate is computed as:
  $$F_{Hz} = \text{clamp}\left(1.0 + \frac{\text{Invocations}_{10s}}{10.0} \times 15.0, 1.0, 50.0\right) \text{ Hz}$$
- **Visual Behavior**: F_Hz drives the frequency of the emissive glow scaling animation in ThreeJS. If $F_{Hz} < 2.0$, the cluster falls back to low-frequency breathing resting oscillations (0.5 Hz).

### II. Latency (Latency_ms) $\rightarrow$ Action Potential Velocity
- **Formula**: The speed of particle packets flowing down the connection curve is calculated as:
  $$V_{mps} = \text{clamp}\left(150.0 \times \frac{1000.0}{\text{Latency}_{ms}}, 10.0, 160.0\right) \text{ m/s}$$
- **Visual Behavior**: Driven directly in the custom vertex shader. High latencies lower velocity, simulating localized synaptic fatigue. When latency drops below target bounds, velocity returns to maximum speed.

### III. Queue Depth (QueueLength) $\rightarrow$ Synaptic Fiber Thickness
- **Formula**: The visual thickness of the Bezier spline represents queue depths:
  $$D_{mm} = \text{clamp}\left(0.5 + \frac{\text{QueueLength}}{10.0} \times 2.5, 0.5, 4.0\right) \text{ mm}$$
- **Visual Behavior**: Real-time adjustment of the line mesh geometry thickness. Overloaded queues swell visually to show backpressure.

### IV. Memory Retrieval Count $\rightarrow$ Hippocampal Voxel Intensity
- **Formula**: Number of memory nodes retrieved maps to temporal lobe particle density:
  $$\text{Density}_{\text{particles}} = \text{clamp}(100 + \text{RetrievalCount} \times 150, 100, 2000)$$
- **Visual Behavior**: Increases the volume of deep purple particles emitted from the Hippocampus.

### V. Prediction Depth $\rightarrow$ OFC Arborization Branching
- **Formula**: Number of prediction alternatives drives the dendritic branching complexity:
  $$\text{Branching}_{\text{subdivisions}} = \text{clamp}(2 + \text{AlternativesCount} \times 3, 2, 20)$$
- **Visual Behavior**: Dynamic recursion depth in the procedurally generated prediction tree geometry.

### VI. CPU & RAM Telemetry $\rightarrow$ Neuron Core Glow & Scale
- **Formula**: Core glow intensity and scaling are driven by global metabolic limits:
  $$\text{Intensity}_{\text{lumens}} = \text{clamp}\left(0.2 + \frac{\text{RAM}_{\text{MB}}}{\text{MaxRAM}_{\text{MB}}} \times 1.8, 0.2, 2.0\right)$$
  $$\text{Scale}_{\text{factor}} = \text{clamp}\left(0.9 + \frac{\text{CPU}_{\%}}{100.0} \times 0.4, 0.9, 1.3\right)$$
- **Visual Behavior**: Core region geometries scale and glow brighter as resource consumption increases.

### VII. Exception Occurrences $\rightarrow$ Localized Membrane Disturbance
- **Formula**: Exceptions trigger a local glitch factor:
  $$\text{Glitch}_{\text{factor}} = \text{Exceptions}_{10s} \times 3.5$$
- **Visual Behavior**: Localized to the failing subsystem only (e.g. Occipital for perception failure). Triggers erratic vertex jitter, chromatic aberration offsets (up to 0.8), and red flashing outlines, while the rest of the brain remains stable.

### VIII. Co-Firing Sync $\rightarrow$ Synaptic Phase-Locking (Hebbian Synchronization)
- **Formula**: Co-active method calls synchronize their firing phase:
  $$\theta_i(t) = \theta_j(t) \quad \text{if } F_i, F_j > 10.0 \text{ Hz}$$
- **Visual Behavior**: Co-firing neuron clusters align their pulsing patterns in phase, displaying a synchronized heartbeat pulse.

---

# 17. Telemetry JSON Schema Payload

The UI client consumes this telemetry payload from the backend to drive the 3D visualization parameters:

```json
{
  "timestamp": 1783452391.032,
  "tick": 1042,
  "system_state": "RUNNING",
  "cpu_percent": 18.5,
  "ram_mb": 12.4,
  "active_threads": 2,
  "subsystems": {
    "perception": {
      "invocations": 14,
      "latency_ms": 4.2,
      "errors": 0,
      "queue_depth": 0
    },
    "attention": {
      "invocations": 14,
      "latency_ms": 12.8,
      "errors": 0,
      "queue_depth": 0
    },
    "working_memory": {
      "invocations": 14,
      "latency_ms": 3.1,
      "errors": 0,
      "queue_depth": 0,
      "workspace_references": 8
    },
    "long_term_memory": {
      "invocations": 14,
      "latency_ms": 345.1,
      "errors": 0,
      "queue_depth": 1,
      "retrieval_count": 3
    },
    "world_model": {
      "invocations": 14,
      "latency_ms": 28.4,
      "errors": 0,
      "queue_depth": 0,
      "belief_nodes": 242,
      "belief_relationships": 89
    },
    "prediction": {
      "invocations": 14,
      "latency_ms": 182.3,
      "errors": 0,
      "queue_depth": 0,
      "prediction_alternatives": 4
    },
    "goals": {
      "invocations": 14,
      "latency_ms": 8.7,
      "errors": 0,
      "queue_depth": 0,
      "active_goals": 3
    },
    "values": {
      "invocations": 14,
      "latency_ms": 19.2,
      "errors": 0,
      "queue_depth": 0
    },
    "executive": {
      "invocations": 14,
      "latency_ms": 1.2,
      "errors": 0,
      "queue_depth": 0
    },
    "learning": {
      "invocations": 14,
      "latency_ms": 145.6,
      "errors": 0,
      "queue_depth": 0
    },
    "identity": {
      "invocations": 14,
      "latency_ms": 2.4,
      "errors": 0,
      "queue_depth": 0
    },
    "language": {
      "invocations": 6,
      "latency_ms": 94.1,
      "errors": 0,
      "queue_depth": 0
    }
  }
}
```
