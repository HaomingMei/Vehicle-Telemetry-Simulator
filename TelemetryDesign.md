# Vehicle Telemetry Simulator

## Goals

- Simulate sensors on a rail vehicle.
- Build a monitor that reads and logs sensor data.
- Stream the sensor data to a client.

## High-level design

Run three independent processes on one Mac. Each can start and stop
separately, so the simulator can exercise disconnects and restarts.

```mermaid
flowchart LR
    device("Device simulator") <-->|Virtual UART| monitor("Telemetry system")
    monitor -->|ZeroMQ PUB/SUB over localhost TCP| client("Monitoring client")
    monitor -->|Local logging| log[("telemetry.csv")]
```

### Device simulator

The device simulator collects readings from multiple simulated sensors
at configured intervals using Tokio.

```mermaid
flowchart LR
    subgraph device["Device simulator"]
        speed["Speed sensor"] --> collector["Sensor data collection"]
        temp["Temperature sensor"] --> collector
        config["Sampling intervals"] --> collector
        collector --> encoder["Packet encoder"]
    end
    encoder -->|Virtual UART| monitor["Telemetry system"]
```

Each measurement carries a **sensor ID**, **raw value**, and **sequence number**.
The simulator encodes measurements into packets and sends them over a
virtual UART. A connected pair of pseudoterminals (PTYs) provides the
serial byte stream on macOS.

### Telemetry system

```mermaid
flowchart TD
    serial["Serial interface"] -->|Bytes| decoder["Packet decoder"]
    decoder -->|Measurements| manager["Management layer"]
    manager -->|Timestamped readings| logger["Local logger"]
    manager -->|Timestamped readings| publisher["ZeroMQ PUB"]
    logger --> file[("telemetry.csv")]
    publisher -->|TCP| subscriber["Client · ZeroMQ SUB"]
```

The serial interface reads bytes and the decoder reconstructs packets.
Management timestamps each reading on receipt, looks up the unit by sensor
ID, and routes the reading to both the local logger and the ZeroMQ publisher.
The timestamp records when management received the reading, which can be
later than the sample time.

#### Local CSV log

The logger writes a single header to `telemetry.csv`, followed by one row
per reading in receipt order. Sensors can report at different rates.

| Column | Meaning |
| --- | --- |
| `timestamp_us` | Time management received the reading, in microseconds since the Unix epoch |
| `sensor_id` | Numeric sensor ID used to look up the sensor name and unit |
| `sequence` | Per-sensor sequence number from the device simulator |
| `value` | Raw numeric reading in the sensor's configured unit |

Keep units in the sensor metadata so each row contains only numeric fields.

### Monitoring client

The publisher binds to a local TCP endpoint such as `tcp://127.0.0.1:5555`.
The client connects with a ZeroMQ SUB socket and subscribes to live readings.
Subscribers can miss messages while disconnected or when they fall behind.
Local logging continues independently of client availability.

## Proposed UART synchronization

```mermaid
sequenceDiagram
    participant D as Device simulator
    participant T as Telemetry system
    D->>T: HELLO (session ID)
    T-->>D: READY (session ID)
    D->>T: Measurement (sensor ID, sequence, value)
    T-->>D: ACK (sensor ID, sequence)
    opt No measurements during heartbeat interval
        D->>T: HEARTBEAT
    end
    opt No valid packets before timeout
        T->>T: Mark device unresponsive
    end
```

- **Startup** — The simulator waits for a matching `READY` before streaming.
  A new session resets sequence tracking.
- **Sequence numbers** — Each sensor increments its own counter. A gap
  indicates a missing reading. A counter alone cannot detect silence.
- **Acknowledgment** — The proposed `ACK` confirms that the telemetry system
  accepted a valid measurement. It does not confirm disk storage or client
  delivery. ZeroMQ subscribers send no application ACKs in this design.
- **Heartbeat and timeout** — Each valid measurement or heartbeat resets
  the device timer. Set the timeout longer than the heartbeat interval.
  Track each sensor's last reading separately so a healthy device cannot
  mask a stalled sensor.

### Open protocol decisions

- **Virtual UART** — How should the decoder identify packet boundaries?
- **Missing ACK** — Should the simulator retry or send the next reading?
  If it retries, how should management handle duplicates?
- **Timing** — What heartbeat interval, device timeout, and per-sensor
  thresholds should the simulator and monitor use?
- **Client reconnect** — Should the client wait for the next live reading
  or request a snapshot of the latest values?

## Milestone 1 — Local telemetry pipeline

Run the telemetry system as a single, synchronous process. Inject
predefined measurements directly into management so the same pipeline
can later accept decoded UART measurements.

```mermaid
flowchart LR
    data["Predefined measurements"] --> manager["Management layer"]
    manager --> logger["Local logger"]
    logger --> file[("telemetry.csv")]
```

### Requirements

- Process predefined measurements from multiple sensors.
- Use the sensor configuration to identify each reading's source and unit.
- Record when the telemetry system receives each measurement.
- Log each measurement to a local CSV file in receipt order.
- Use a stateful logger that keeps the file open across measurements and
  flushes buffered data before shutdown.
- Report file I/O errors to the user.

### Example output

```csv
timestamp_us,sensor_id,sequence,value
1766304000000000,1,0,65
1766304000000000,2,0,32
1766304000000001,1,1,67
1766304000000002,2,1,33
```

### Success criterion

Running `cargo run` produces `telemetry.csv` with the header above and one
row per input in the original order. Check IDs, sequence numbers, and values
against the example. Timestamps reflect the run and may coincide.

### Rust concepts to practice

Use structs and enums to represent measurements and sensors. Explore
ownership and borrowing between modules, collections for sensor metadata,
a trait for the logger, and `Result` for file I/O.

### Out of scope

Defer the device simulator, virtual UART, Tokio, heartbeats, acknowledgments,
ZeroMQ, and networking.
