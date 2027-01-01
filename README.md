# Vehicle Telemetry Simulator

A Rust project for simulating rail vehicle sensors and testing what happens to telemetry when a device disconnects or a monitoring client restarts.

## Planned architecture

```mermaid
flowchart LR
    device("Device simulator") <-->|Virtual UART| monitor("Telemetry system")
    monitor -->|ZeroMQ PUB/SUB over localhost TCP| client("Monitoring client")
    monitor -->|Local logging| log[("telemetry.csv")]
```

Three processes will run independently on one Mac. The device simulator sends sensor readings over a virtual serial connection. The telemetry system timestamps each reading on arrival, writes it to a local CSV file, and publishes it to the monitoring client.

If the client disconnects, it can miss live readings while the telemetry system continues logging locally.

## Current progress

The simulator loads [sensor definitions](src/sensors.toml) from TOML. Local CSV logging is in progress. Virtual UART and ZeroMQ streaming are planned.

See the [design notes](TelemetryDesign.md) for packet handling, the CSV format, and the proposed heartbeat and timeout behavior.
