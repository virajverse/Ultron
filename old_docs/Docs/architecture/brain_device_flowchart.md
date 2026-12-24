# Universe #1 Brain: 25+ Device Integration Closed-Loop Flowchart

```mermaid
flowchart TD
    %% =========================================================================
    %% 1. SENSORY INGESTION & DRIVERS
    %% =========================================================================
    subgraph Sensory_Ingestion ["1. Sensory Ingestion (Connector Layer)"]
        %% Visual Inputs
        Dev_RGB["RGB Camera"]
        Dev_Lidar["Depth LiDAR"]
        Dev_Thermal["Thermal Camera"]
        Dev_Eye["Eye-Tracker"]
        Dev_IR["IR Range Finder"]

        %% Auditory Inputs
        Dev_Mic["Spatial Mic Array"]
        Dev_Ultra["Ultrasound Detector"]
        Dev_Vocal["Vocal Input Mic"]

        %% Biometrics
        Dev_EEG["EEG Headband"]
        Dev_HRM["Heart-Rate PPG"]
        Dev_GSR["GSR Skin Sensor"]

        %% Inertial & Telemetry
        Dev_IMU["6-Axis IMU"]
        Dev_Torque["Torque Joint Sensor"]
        Dev_Temp["Temp/Humidity DHT22"]
        Dev_Gas["Gas MQ-135 Sensor"]
        Dev_Light["LDR Light Sensor"]

        %% Digital Feeds
        Dev_Win["OS Window Focus API"]
        Dev_Clip["OS Clipboard Monitor"]
        Dev_URL["Browser URL Tracker"]
        Dev_Shell["Exec Shell Logger"]
    end

    %% =========================================================================
    %% 2. PIPELINES & DATA NORMALIZATION
    %% =========================================================================
    subgraph Data_Normalization ["2. Perception Pipelines (TimeSync & Registry)"]
        RawSync["Sensor TimeSync (ClockProvider)"]
        SensReg["Sensor Registry & Event Bus"]
        
        %% Pipeline Ingestion
        Pipe_Vision["Vision Pipeline (YOLO & OCR)"]
        Pipe_Audio["Audio Pipeline (Transcriber & Classifier)"]
        Pipe_Bio["Biometric Classifier"]
        Pipe_Estimator["State Estimator (IMU/Torque)"]
        Pipe_Context["Digital Context Manager"]

        Dev_RGB & Dev_Lidar & Dev_Thermal & Dev_Eye & Dev_IR --> RawSync
        Dev_Mic & Dev_Ultra & Dev_Vocal --> RawSync
        Dev_EEG & Dev_HRM & Dev_GSR --> RawSync
        Dev_IMU & Dev_Torque & Dev_Temp & Dev_Gas & Dev_Light --> RawSync
        Dev_Win & Dev_Clip & Dev_URL & Dev_Shell --> RawSync

        RawSync --> SensReg
        
        SensReg -->|Visual Streams| Pipe_Vision
        SensReg -->|Acoustic Streams| Pipe_Audio
        SensReg -->|Biometric Vectors| Pipe_Bio
        SensReg -->|Inertial Telemetry| Pipe_Estimator
        SensReg -->|OS & Shell Events| Pipe_Context
    end

    %% =========================================================================
    %% 3. THE COGNITIVE LOOP BACKBONE
    %% =========================================================================
    subgraph Perception_Ingress ["3. Understanding & Scene Building"]
        Pipe_Vision & Pipe_Audio & Pipe_Bio & Pipe_Estimator & Pipe_Context --> ObjBuilder["Object Builder (Standardized Node Schema)"]
        ObjBuilder --> SceneBuilder["Scene Builder (Spatial Overlap Solver)"]
        SceneBuilder --> WM_Belief["World Model (Phase 6: Entity Resolution & Belief Graph)"]
        WM_Belief --> Filter["Attention Confidence Filter (Threshold: 0.10)"]
    end

    subgraph Attention_Competition ["4. Winner-Take-All Attention Selector"]
        Filter --> CapLimit["Cap Candidates Limit (Default: 100)"]
        CapLimit --> PriorityScoring["Parallel Priority Scoring (Saliency, Novelty, Urgency, Goals, Identity, Workspace)"]
        PriorityScoring --> Boost_Switch["Starvation Boost & Context Switch Penalty"]
        Boost_Switch --> InterruptCheck{"Critical Interrupt Check? (Urgency >= 0.85)"}
        InterruptCheck -->|Yes| PushCheckpoint["Push active focus to Checkpoint Stack"]
        PushCheckpoint --> WTA_Select["Winner-Take-All Selector (Max: 10 nodes)"]
        InterruptCheck -->|No| WTA_Select
    end

    subgraph Active_Memory ["5. Active Workspace (Working Memory)"]
        WTA_Select --> WM_Registry["Reference Registry (Pointers to nodes)"]
        WM_Registry --> WM_Decay["Decay Processor (Activation & Attention Decay)"]
        WM_Decay --> WM_Eviction["Eviction Model (Prunes if < 0.15)"]
        WM_Registry --> WM_Pinning["Goal Pinning & Rehearsal Locks"]
    end

    subgraph Cognition_Core ["6. Cognitive Search, Predictions & Valuation"]
        WM_Pinning & WM_Registry --> WM_Query["World Model active Belief Query"]
        WM_Query --> LTM_Search["LTM Database Retrieval (SQLite vector/semantic/temporal search)"]
        WM_Query --> PredEngine["Prediction Engine (Branching alternatives probability)"]
        WM_Query --> GoalEngine["Goal Manager (Hierarchy & Conflict Trees)"]
        WM_Query --> ValueEngine["Value System (Risk, Ethics, Safety, Preferences)"]
    end

    subgraph Gating_Validation ["7. Decision Action Selection & Gating"]
        LTM_Search & PredEngine & GoalEngine & ValueEngine --> DecScoring["Decision Candidate Generator & Utility Scorer"]
        DecScoring --> DecRanking["Decision ArgMax Selection & Ranking"]
        DecRanking --> SafetyGate["Safety Policy Verification Gate"]
        SafetyGate --> IdentityGate["Identity Integrity Check (Self-Continuity)"]
    end

    subgraph Executive_Orchestrator ["8. Orchestration & Learning"]
        IdentityGate --> ExecLoop["Executive Clock ticks (Orchestrates stages)"]
        ExecLoop --> LearningPipe["Learning Pipeline (Post-action TD-Error & Synaptic updates to LTM)"]
        LearningPipe -->|Update Graph weights/entities| WM_Belief
    end

    subgraph Actuator_Translation ["9. Motor Output & Translation"]
        ExecLoop --> LangFormatter["Language System (Parser & Format Command)"]
        LangFormatter --> MotorAdapters["Motor Adapters (Actuator current limiters/PWM clocks)"]
    end

    %% =========================================================================
    %% 4. ACTUATION LAYER
    %% =========================================================================
    subgraph Actuators_Actuation ["10. Device Actuation (Execution)"]
        %% Robotic & Mechanical
        Act_Arm["Bionic Arm Steppers"]
        Act_Legs["Bipedal PWM Servos"]
        Act_Wheels["H-Bridge Drive Wheels"]
        Act_Face["Facial Expression Servos"]

        %% Digital Outlets
        Act_TTS["Speaker TTS Audio"]
        Act_GPU["GPU Canvas Renderer"]
        Act_File["File Output Writer"]
        Act_Shell["OS Shell command runner"]

        %% IoT controls
        Act_Thermostat["Thermostat Relay"]
        Act_Vent["HVAC Vents Fan Relay"]
        Act_Dimmer["Dimmer Lux Relay"]

        MotorAdapters --> Act_Arm & Act_Legs & Act_Wheels & Act_Face
        MotorAdapters --> Act_TTS & Act_GPU & Act_File & Act_Shell
        MotorAdapters --> Act_Thermostat & Act_Vent & Act_Dimmer
    end

    %% =========================================================================
    %% 5. ENVIRONMENT & CLOSED-LOOP FEEDBACK PATHWAYS (15 LOOPS)
    %% =========================================================================
    subgraph Environment ["11. Physical & Digital Environment Changes"]
        Act_Arm & Act_Legs & Act_Wheels & Act_Face -->|Environmental changes| Phys_State["Physical Coordinates & Spatial State Shifts"]
        Act_TTS & Act_GPU & Act_File & Act_Shell -->|Operating system updates| Dig_State["Digital State Shifts (Tabs, Clipboard, Files)"]
        Act_Thermostat & Act_Vent & Act_Dimmer -->|Climatic/Lighting updates| Env_State["Climatic & Illumination Lux changes"]
    end

    %% Closed loop connections (The 15 loops back to Sensors Ingestion)
    Phys_State -->|Loop 1: Camera Vision feedback| Dev_RGB
    Phys_State -->|Loop 2: LiDAR distance updates| Dev_Lidar
    Phys_State -->|Loop 3: Eye tracker visual focal shifts| Dev_Eye
    Phys_State -->|Loop 4: Ultrasonic sensor distance changes| Dev_Ultra
    Phys_State -->|Loop 5: Bipedal leg balance changes| Dev_IMU
    Phys_State -->|Loop 6: Joint stepper angle torque feedback| Dev_Torque

    Dig_State -->|Loop 7: Focused Tab updates| Dev_Win
    Dig_State -->|Loop 8: Clipboard text modifications| Dev_Clip
    Dig_State -->|Loop 9: Navigation URL changes| Dev_URL
    Dig_State -->|Loop 10: Subprocess exec logs| Dev_Shell
    Dig_State -->|Loop 11: File modification events| Dev_Clip

    Env_State -->|Loop 12: Temperature shifts| Dev_Temp
    Env_State -->|Loop 13: HVAC gas extraction| Dev_Gas
    Env_State -->|Loop 14: Dimmer light level change| Dev_Light
    Env_State -->|Loop 15: Heart rate changes via audio Synthesizer feedback| Dev_HRM

    %% Global styling
    style Sensory_Ingestion fill:#2d1a29,stroke:#ff79c6,stroke-width:2px;
    style Actuators_Actuation fill:#1a282d,stroke:#8be9fd,stroke-width:2px;
    style Environment fill:#1d291b,stroke:#50fa7b,stroke-width:2px;
    style Attention_Competition fill:#343b58,stroke:#f8f8f2,stroke-width:1px;
    style Active_Memory fill:#343b58,stroke:#f8f8f2,stroke-width:1px;
    style Cognition_Core fill:#343b58,stroke:#f8f8f2,stroke-width:1px;
```
