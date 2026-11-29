mini/
├── bin/
│   ├── broker/          # main() that starts a broker
│   ├── producer/        # CLI producer for testing
│   └── consumer/        # CLI consumer for testing
├── internals/
│   ├── protocol/        # Phase 1: framing, request/response types, serialization
│   ├── server/          # Phase 1: TCP server, connection handling
│   ├── broker/          # Phase 1: topic registry, request routing
│   ├── storage/         # Phase 2: log, segments, offset index, recovery
│   ├── partition/       # Phase 3: partition manager, key routing
│   ├── group/           # Phase 4: consumer groups, coordinator, offset commits
│   ├── replication/     # Phase 5: leader/follower sync, ISR, acks
│   ├── raft/            # Phase 6: elections, heartbeats, terms
│   ├── cluster/         # Phase 7: metadata store, broker registry, discovery
│   ├── reliability/     # Phase 8: dedup, retries, DLQ, backpressure
│   └── metrics/         # Phase 9: metrics, health checks
├── client/              # Producer and consumer library used by cmd/ and tests
├── config/              # Config files (ports, data dirs, cluster members)
├── test/
│   ├── integration/     # Multi-component tests (produce then consume)
│   └── chaos/           # Kill brokers, drop network traffic (Phase 5+)
├── scripts/             # Start a local 3-broker cluster, benchmarks
├── docs/                # Protocol spec, design notes per phase
└── README.md