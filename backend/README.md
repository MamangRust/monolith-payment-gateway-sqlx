# Distributed Modular Monolith — Rust Payment Gateway Platform

A production-grade, highly resilient, and fully observable **modular-monolith payment gateway backend** built in **Rust** (Edition 2024). Designed around domain-driven service boundaries following Clean Architecture principles, it retains the operational and deployment simplicity of a single deployment unit while maintaining logical isolation typical of microservices.

Each financial and identity business domain — Users, Roles, Cards, Merchants, Saldo, Topups, Transactions, Transfers, Withdrawals — lives in its own self-contained Rust crate under `crates/`. These modules communicate synchronously via lightweight **gRPC** protocols powered by **Tonic** and **Prost**, exposing a unified entry point through a **REST API Gateway** built with **Axum** and NGINX.

The platform is fortified with a **comprehensive observability suite** (Prometheus, Grafana, Loki, Jaeger, OpenTelemetry), robust connection pooling via **PgBouncer**, **isolated Redis caching**, **local-first LRU in-process caching** (`moka` crate using serialized `Bytes` to minimize allocation storms), **aggressive memory purging** via direct FFI bindings to `mimalloc`, **runtime load shedding** driven by an RSS-aware `MemoryPressureMonitor`, and Kubernetes configurations ready for production auto-scaling.

---

## Key Features

| Domain | Capabilities |
| :--- | :--- |
| **Auth & Users** | Secure registration, multi-factor login, stateless JWT access/refresh token lifecycle, password reset workflows, OTP email verification, and `GetMe` profile resolver. |
| **Roles & RBAC** | Custom permission configuration, granular access control matrices, and sub-second permission evaluation cached via Redis. |
| **Cards & VCC** | Virtual and debit card CRUD operations with soft-delete capabilities, card activation/suspension toggles, and multi-dimensional transaction analytics (daily/monthly/yearly topup, withdraw, transfer). |
| **Merchants** | Fully featured merchant onboarding, profile details management, business data registration, and merchant performance/transaction reports with full data restoration capabilities (soft delete & restore). |
| **Saldo (Balance)** | High-throughput, thread-safe real-time balance calculations, optimistic concurrency locks, and localized balances. |
| **Topup** | Balance loading ledger engine supporting multiple payment methods, detailed transactions logging, and soft-delete audit records. |
| **Transaction** | Centralized financial audit ledger collecting transaction events across the system, global search filters, status tracking, and monthly/yearly volume reports. |
| **Transfer** | Safe peer-to-peer card-to-card or user-to-user funds settlement with balance debit/credit synchronization and event-driven logging. |
| **Withdraw** | Funds settlement from user cards to external accounts/banks, daily transaction threshold limits, and status processing pipelines. |
| **Observability** | Multi-dimensional metrics (Prometheus + Grafana), log aggregation (Loki), end-to-end distributed tracing (Jaeger + OpenTelemetry), and resource monitors (Node, Postgres Exporters). |
| **Deployment** | Local orchestration using Docker Compose (featuring individual Redis instances and PgBouncer), and auto-scaling Kubernetes manifests configured with Horizontal Pod Autoscalers (HPA). |

---

## Architecture Overview

The platform implements a **Distributed Modular Monolith** architecture. Each business service is logical, decoupled, and self-contained inside the `crates/` directory, possessing its own independent gRPC boundary. An **API Gateway** (Axum + NGINX) acts as the unified edge router, routing and translating client REST HTTP requests into fast gRPC downstream communications.

### Core Architecture Principles

- **Domain-Driven Boundary Isolation**: Every Rust crate owns its database access, caching layers, and service logic, strictly forbidding cross-boundary database sharing.
- **Clean Architecture**: Standardized layers of `handler → service → repository` ensure that business domains remain unaffected by framework or database changes.
- **PgBouncer Pooling**: Employs connection pooling to avoid PostgreSQL socket exhaustion across the multiple concurrent modular services.
- **Local-First LRU Cache**: Integrates `moka` local caching of serialized `Bytes` at the service layer, cutting down Redis network roundtrips and eliminating bulk deserialization heap allocations.
- **FFI Allocator Tuning**: Integrates direct Rust FFI bindings to the modern `mimalloc` memory allocator, setting a `1000ms` purge delay and forcing page decommits to aggressively release unused physical pages back to the OS.
- **Self-Healing Resource Reclamation**: Tracks active process RSS via `sysinfo`. Automatically purges physical memory allocations when memory usage crosses high watermarks, and flushes local caches when critical thresholds are breached.
- **OTel Telemetry Integration**: Standardized OpenTelemetry middleware injects trace IDs across gRPC boundaries, allowing seamless trace propagation from the client REST HTTP edge down to postgres operations.

```mermaid
graph TB
    classDef client fill:#0f172a,stroke:#38bdf8,color:#e0f2fe,stroke-width:2px,font-weight:bold
    classDef gateway fill:#1e293b,stroke:#22d3ee,color:#cffafe,stroke-width:2px,font-weight:bold
    classDef domain fill:#1e1b4b,stroke:#818cf8,color:#e0e7ff,stroke-width:1.5px
    classDef infra fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px
    classDef obs fill:#052e16,stroke:#4ade80,color:#dcfce7,stroke-width:1.5px

    Client["Client Applications<br/>(Web / Mobile / API)"]:::client

    subgraph APIGateway["API Gateway — NGINX + Axum"]
        direction LR
        REST["REST API Endpoints<br/>/api/*"]
        Swagger["Swagger UI<br/>/swagger-ui/"]
        AuthMW["JWT Auth<br/>Middleware"]
    end
    class APIGateway gateway

    Client --> APIGateway

    subgraph BusinessServices["Business Domain Services (Tonic gRPC)"]
        direction TB

        subgraph IdentityDomain["Identity & Access"]
            AUTH["Auth Service<br/>JWT & OTP Verification"]
            USER["User Service<br/>Profile Management"]
            ROLE["Role Service<br/>RBAC & Permissions"]
        end

        subgraph MerchantDomain["Merchant Management"]
            MERCH["Merchant Service<br/>Onboarding & Profiling"]
        end

        subgraph FinanceDomain["Finance & Ledger Suite"]
            CARD["Card Service<br/>VCC & Card Analytics"]
            SALDO["Saldo Service<br/>Real-time Balance Tracker"]
        end

        subgraph TransactionDomain["Transfers & Transactions"]
            TOPUP["Topup Service<br/>Balance Funding Engine"]
            TXN["Transaction Service<br/>Central Audit Register"]
            TRANSFER["Transfer Service<br/>P2P Card-to-Card Transfer"]
            WITHDRAW["Withdraw Service<br/>Outbound Fund Settlement"]
        end

        %% Inter-Service gRPC Communications
        AUTH -->|"gRPC"| USER
        AUTH -->|"gRPC"| ROLE
        USER -->|"gRPC"| ROLE
        CARD -->|"gRPC"| USER
        MERCH -->|"gRPC"| USER
        SALDO -->|"gRPC"| CARD
        TOPUP -->|"gRPC"| CARD
        TOPUP -->|"gRPC"| SALDO
        TXN -->|"gRPC"| CARD
        TXN -->|"gRPC"| MERCH
        TXN -->|"gRPC"| SALDO
        TRANSFER -->|"gRPC"| CARD
        TRANSFER -->|"gRPC"| SALDO
        WITHDRAW -->|"gRPC"| CARD
        WITHDRAW -->|"gRPC"| SALDO
    end
    class BusinessServices domain

    APIGateway -->|"gRPC"| BusinessServices

    subgraph Infrastructure["Infrastructure Layer"]
        direction LR
        PGBOUNCER["PgBouncer<br/>Connection Pooler :6432"]
        PG[("PostgreSQL<br/>PAYMENT_GATEWAY DB")]
        REDIS[("Redis Cache Cluster<br/>11 Isolated Databases")]
        MIMALLOC["mimalloc Allocator<br/>Purge Tuning FFI"]
        MOKA["moka LRU Cache<br/>In-Process Layer"]
    end
    class Infrastructure infra

    BusinessServices -->|"gRPC / SQL"| PGBOUNCER
    PGBOUNCER --> PG
    BusinessServices -->|"Cache / Invalidate"| REDIS
    BusinessServices -.->|"Active Memory Tuning"| MIMALLOC

    subgraph Observability["Observability Stack"]
        direction LR
        PROM["Prometheus<br/>Metrics Engine"]
        LOKI["Loki<br/>Log Aggregator"]
        JAEGER["Jaeger<br/>Distributed Traces"]
        GRAFANA["Grafana<br/>Unified Dashboards"]
        OTEL["OTel Collector<br/>Telemetry Pipeline"]
    end
    class Observability obs

    BusinessServices -.->|"/metrics"| PROM
    BusinessServices -.->|"Traces"| OTEL
    OTEL -.-> JAEGER
    PROM -.-> GRAFANA
    LOKI -.-> GRAFANA
    JAEGER -.-> GRAFANA
```

---

## Service Catalog

The modular architecture consists of **12 logical micro-applications** plus supporting database and migrations, separated into decoupled crates:

```mermaid
graph LR
    classDef svc fill:#1e1b4b,stroke:#a78bfa,color:#ede9fe,stroke-width:1px,rx:8
    classDef gw fill:#1e293b,stroke:#22d3ee,color:#cffafe,stroke-width:2px,rx:8,font-weight:bold
    classDef support fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1px,rx:8

    subgraph Gateway
        API["API Gateway<br/>Axum + REST + Swagger"]:::gw
    end

    subgraph Identity["Identity & Access (3)"]
        A1["auth"]:::svc
        A2["user"]:::svc
        A3["role"]:::svc
    end

    subgraph Merchant["Merchant Suite (1)"]
        M1["merchant"]:::svc
    end

    subgraph Finance["Finance & Card Suite (2)"]
        F1["card"]:::svc
        F2["saldo"]:::svc
    end

    subgraph Movements["Fund Transactions (4)"]
        T1["topup"]:::svc
        T2["transaction"]:::svc
        T3["transfer"]:::svc
        T4["withdraw"]:::svc
    end

    subgraph Support["Support Services"]
        S1["genproto"]:::support
        S2["shared"]:::support
    end

    API --> Identity
    API --> Merchant
    API --> Finance
    API --> Movements
```

---

## Internal Service Architecture

Every logical business service is mapped as a decoupled submodule following structured clean architecture rules.

```mermaid
graph TB
    classDef handler fill:#1e3a5f,stroke:#7dd3fc,color:#e0f2fe,stroke-width:1.5px
    classDef service fill:#1e1b4b,stroke:#a78bfa,color:#ede9fe,stroke-width:1.5px
    classDef repo fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px
    classDef infra fill:#052e16,stroke:#4ade80,color:#dcfce7,stroke-width:1.5px
    classDef shared fill:#431407,stroke:#fb923c,color:#fed7aa,stroke-width:1.5px

    subgraph Service["crates/<name>/"]
        direction TB

        CMD["src/main.rs<br/>Entry Point"]

        subgraph Internal["src/"]
            direction TB
            APPS["di.rs<br/>Dependency Wiring"]:::handler
            HANDLER["state.rs<br/>Shared Crate State"]:::handler
            SVC["service.rs<br/>Business Logic"]:::service
            REPO["repository.rs<br/>Data Access Layer"]:::repo
        end

        CMD --> APPS
        APPS --> HANDLER
        APPS --> SVC
        APPS --> REPO
        HANDLER --> SVC
        SVC --> REPO
    end

    subgraph SharedLibs["crates/shared/ — Shared Libraries"]
        direction LR
        DOMAIN["domain/<br/>record / requests"]:::shared
        OBS["observability/<br/>metrics / tracing"]:::shared
        CACHESHARED["cache/<br/>cache_store.rs"]:::shared
        ALLOCATOR["utils/<br/>allocator.rs (mimalloc FFI)"]:::shared
    end

    subgraph PkgLibs["crates/genproto/ — Protobuf Bindings"]
        PB["pb/<br/>Protobuf Generated Code"]:::infra
    end

    REPO --> DOMAIN
    REPO --> PB
    SVC --> DOMAIN
    SVC --> OBS
    APPS --> PB
    APPS --> CACHESHARED
    APPS --> OBS
```

---

## Data & Event Flow

### Synchronous Flow (gRPC & Cache Read-Through)

All external client API requests go through REST API HTTP requests. The API Gateway authorizes the JWT, connects with the correct downstream gRPC modular server using Tonic, checks the Local-first Moka cache, reads/writes from Redis, and fetches PostgreSQL through PgBouncer if a cache miss happens.

```mermaid
sequenceDiagram
    autonumber
    participant C as Client
    participant GW as API Gateway<br/>(Axum + REST)
    participant SVC as Domain Service<br/>(Tonic gRPC Server)
    participant MOKA as Moka Local Cache
    participant REDIS as Redis Database
    participant PGB as PgBouncer
    participant DB as PostgreSQL

    C->>GW: REST HTTP Request (GET/POST/PUT/DELETE)
    GW->>GW: JWT Authentication Check
    GW->>SVC: gRPC Call (Protobuf payload)
    SVC->>MOKA: Query in-process cache (Arc<Bytes>)
    alt Moka Hit
        MOKA-->>SVC: Return Cached Bytes
    else Moka Miss
        SVC->>REDIS: Check Cache
        alt Redis Hit
            REDIS-->>SVC: Return Cached Response
            SVC->>MOKA: Populate Moka Cache
        else Redis Miss
            SVC->>PGB: Acquire Connection
            PGB->>DB: SQL Query execution (SQLx)
            DB-->>PGB: DB Result Set
            PGB-->>SVC: SQL rows mapped
            SVC->>REDIS: Populate Cache for next read
            SVC->>MOKA: Populate Moka Cache
        end
    end
    SVC-->>GW: gRPC Response payload
    GW-->>C: REST HTTP Response (JSON format)
```

---

## Observability Architecture

```mermaid
graph TB
    classDef service fill:#1e1b4b,stroke:#818cf8,color:#e0e7ff,stroke-width:1.5px
    classDef collector fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px
    classDef storage fill:#052e16,stroke:#4ade80,color:#dcfce7,stroke-width:1.5px
    classDef viz fill:#431407,stroke:#fb923c,color:#fed7aa,stroke-width:2px,font-weight:bold

    subgraph Sources["Telemetry Sources"]
        direction TB
        SVCS["All Business Services<br/>(11 services)"]:::service
        NODES["Host / Node"]:::service
        DB_SRC["PostgreSQL Engine"]:::service
    end

    subgraph Collectors["Collection Layer"]
        direction TB
        PROM["Prometheus<br/>Scrapes /metrics"]:::collector
        OTEL["OTel Collector<br/>Receives OTLP spans"]:::collector
    end

    subgraph Storage["Storage Layer"]
        direction TB
        PROM_TSDB["Prometheus TSDB<br/>(Metrics)"]:::storage
        LOKI_STORE["Loki<br/>(Log Index + Chunks)"]:::storage
        JAEGER_STORE["Jaeger<br/>(Trace Storage)"]:::storage
    end

    subgraph Visualization["Visualization & Alerting"]
        GRAFANA["Grafana<br/>Unified Dashboards"]:::viz
    end

    SVCS -->|"/metrics"| PROM
    SVCS -->|"OTLP gRPC"| OTEL
    NODES --> PROM
    DB_SRC --> PROM

    PROM --> PROM_TSDB
    OTEL --> JAEGER_STORE

    PROM_TSDB --> GRAFANA
    LOKI_STORE --> GRAFANA
    JAEGER_STORE --> GRAFANA
```

| Pillar | Tool | Purpose |
| :--- | :--- | :--- |
| **Metrics** | Prometheus + Grafana | Core metrics tracking (CPU, memory, request error rates, gRPC latencies, DB connection states). |
| **Logging** | Loki | Centralized structured JSON logger for indexing logs by service, queryable via LogQL. |
| **Tracing** | OpenTelemetry + Jaeger | Distributed system tracing across API gateway and internal gRPC services. |

### Included Grafana Dashboards
*   **Payment Gateway Services Dashboard** (`payment-gateway-services.json`): Comprehensive overview of all backend service instances, showing memory, thread counts, and active connections.
*   **Cache Performance Dashboard** (`monitoring-cache.json`): Real-time analysis of in-process Moka caching layers and external Redis connections, highlighting hit rates, misses, and memory utilization.
*   **HTTP Metrics Dashboard** (`monitoring-http.json`): Detailed tracking of API Gateway traffic, endpoint latencies, error percentages, and throughput rates.

---

## Deployment Architectures

### Docker Compose (Local Development)

The Docker Compose configuration provisions 11 isolated database setups inside a single containerized environment to replicate real microservices patterns.

```mermaid
flowchart TD
    classDef gateway fill:#1e293b,stroke:#22d3ee,color:#cffafe,stroke-width:2px,font-weight:bold
    classDef core fill:#1e1b4b,stroke:#a78bfa,color:#ede9fe,stroke-width:1.5px
    classDef infra fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px
    classDef obs fill:#052e16,stroke:#4ade80,color:#dcfce7,stroke-width:1.5px

    subgraph DockerCompose["docker-compose.yml — Local Environment"]

        subgraph Gateway["API Gateway"]
            NGINX["NGINX Proxy :80"]
            APIGW["API Gateway Container<br/>Axum + REST :5000"]
        end
        class Gateway gateway

        subgraph Services["Core Service Containers"]
            subgraph Identity["Identity & Access"]
                AUTH["auth-service"]
                USER["user-service"]
                ROLE["role-service"]
            end

            subgraph MerchantSuite["Merchant Domain"]
                MERCH["merchant-service"]
            end

            subgraph FinanceSuite["Finance & Card"]
                CARD["card-service"]
                SALDO["saldo-service"]
            end

            subgraph MovementsSuite["Fund Movements"]
                TOPUP["topup-service"]
                TXN["transaction-service"]
                TRANSFER["transfer-service"]
                WITHDRAW["withdraw-service"]
            end

            %% Inter-Service gRPC Communications
            AUTH -->|"gRPC"| USER
            AUTH -->|"gRPC"| ROLE
            USER -->|"gRPC"| ROLE
            CARD -->|"gRPC"| USER
            MERCH -->|"gRPC"| USER
            SALDO -->|"gRPC"| CARD
            TOPUP -->|"gRPC"| CARD
            TOPUP -->|"gRPC"| SALDO
            TXN -->|"gRPC"| CARD
            TXN -->|"gRPC"| MERCH
            TXN -->|"gRPC"| SALDO
            TRANSFER -->|"gRPC"| CARD
            TRANSFER -->|"gRPC"| SALDO
            WITHDRAW -->|"gRPC"| CARD
            WITHDRAW -->|"gRPC"| SALDO
        end
        class Services core

        subgraph Infra["Infrastructure Suite"]
            PG[("PostgreSQL :5432")]
            PGB[("PgBouncer :6432")]
            REDIS_APIGW[("redis-apigateway :6379")]
            REDIS_AUTH[("redis-auth :6380")]
            REDIS_USER[("redis-user :6381")]
            REDIS_CARD[("redis-card :6382")]
            REDIS_MERCH[("redis-merchant :6383")]
            REDIS_ROLE[("redis-role :6384")]
            REDIS_SALDO[("redis-saldo :6385")]
            REDIS_TXN[("redis-transaction :6386")]
            REDIS_TOPUP[("redis-topup :6387")]
            REDIS_TRANS[("redis-transfer :6388")]
            REDIS_WITHDRAW[("redis-withdraw :6389")]
        end
        class Infra infra

        subgraph Obs["Observability Stack"]
            PROM["Prometheus :9090"]
            GRAFANA["Grafana :3000"]
            LOKI["Loki :3100"]
            JAEGER["Jaeger :16686"]
            OTEL["OTel Collector :4317"]
        end
        class Obs obs
    end

    NGINX --> APIGW
    APIGW -->|"gRPC"| Services
    Services -->|"gRPC/SQL"| PGB
    PGB --> PG

    AUTH --> REDIS_AUTH
    USER --> REDIS_USER
    CARD --> REDIS_CARD
    MERCH --> REDIS_MERCH
    ROLE --> REDIS_ROLE
    SALDO --> REDIS_SALDO
    TOPUP --> REDIS_TOPUP
    TXN --> REDIS_TXN
    TRANSFER --> REDIS_TRANS
    WITHDRAW --> REDIS_WITHDRAW
    APIGW --> REDIS_APIGW

    Services -.->|"Metrics"| PROM
    Services -.->|"Traces"| OTEL
    OTEL -.-> JAEGER
    PROM -.-> GRAFANA
    LOKI -.-> GRAFANA
```

### Kubernetes (Production Ready)

Our enterprise Kubernetes infrastructure resides inside the dedicated `payment-gateway` namespace, configuring scalable nodes utilizing Horizontal Pod Autoscalers.

```mermaid
flowchart TD
    classDef k8s fill:#0c1222,stroke:#38bdf8,color:#e0f2fe,stroke-width:2px,font-weight:bold
    classDef pod fill:#1e1b4b,stroke:#a78bfa,color:#ede9fe,stroke-width:1.5px
    classDef hpa fill:#3b0764,stroke:#c084fc,color:#f3e8ff,stroke-width:1px,font-style:italic
    classDef infra fill:#172554,stroke:#60a5fa,color:#dbeafe,stroke-width:1.5px
    classDef obs fill:#052e16,stroke:#4ade80,color:#dcfce7,stroke-width:1.5px
    classDef job fill:#431407,stroke:#fb923c,color:#fed7aa,stroke-width:1.5px

    subgraph K8S["Kubernetes Cluster — namespace: payment-gateway"]

        subgraph Ingress["Ingress Controller"]
            NGINX["NGINX Ingress<br/>+ TLS Termination"]:::k8s
        end

        subgraph CorePods["Core Service Pods + HPAs"]
            direction TB

            subgraph GatewayPod["API Gateway Edge"]
                APIGW["apigateway-pod"]:::pod
                APIGW_HPA["↕ HPA"]:::hpa
            end

            subgraph IdentityPods["Identity Suite"]
                AUTH["auth-pod"]:::pod
                USER["user-pod"]:::pod
                ROLE["role-pod"]:::pod
                AUTH_HPA["↕ HPA"]:::hpa
                USER_HPA["↕ HPA"]:::hpa
            end

            subgraph MerchPods["Merchant Domain"]
                MERCH["merchant-pod"]:::pod
            end

            subgraph FinancePods["Finance & Ledger"]
                CARD["card-pod"]:::pod
                SALDO["saldo-pod"]:::pod
            end

            subgraph TransPods["Transaction Engine"]
                TOPUP["topup-pod"]:::pod
                TXN["transaction-pod"]:::pod
                TRANSFER["transfer-pod"]:::pod
                WITHDRAW["withdraw-pod"]:::pod
            end

            %% Inter-Service gRPC Communications
            AUTH -->|"gRPC"| USER
            AUTH -->|"gRPC"| ROLE
            USER -->|"gRPC"| ROLE
            CARD -->|"gRPC"| USER
            MERCH -->|"gRPC"| USER
            SALDO -->|"gRPC"| CARD
            TOPUP -->|"gRPC"| CARD
            TOPUP -->|"gRPC"| SALDO
            TXN -->|"gRPC"| CARD
            TXN -->|"gRPC"| MERCH
            TXN -->|"gRPC"| SALDO
            TRANSFER -->|"gRPC"| CARD
            TRANSFER -->|"gRPC"| SALDO
            WITHDRAW -->|"gRPC"| CARD
            WITHDRAW -->|"gRPC"| SALDO
        end

        subgraph InfraPods["Infrastructure Pods"]
            PG[("PostgreSQL DB + PVC")]:::infra
            PGB["PgBouncer Daemon"]:::infra
            REDIS_CLUSTER[("Redis Cluster + PVC")]:::infra
        end

        subgraph ObsPods["Observability Pods"]
            PROM["Prometheus Pod"]:::obs
            GRAFANA["Grafana Pod"]:::obs
            LOKI["Loki Pod + PVC"]:::obs
            JAEGER["Jaeger Pod"]:::obs
            OTEL["OTel Collector Pod"]:::obs
        end

        subgraph Jobs["Jobs & Workers"]
            MIGRATE["Migration Job"]:::job
        end
    end

    NGINX --> APIGW
    APIGW -->|"gRPC"| CorePods
    CorePods --> PGB
    PGB --> PG
    CorePods --> REDIS_CLUSTER

    CorePods -.->|"/metrics"| PROM
    CorePods -.->|"OTLP"| OTEL
    OTEL -.-> JAEGER
    PROM -.-> GRAFANA
    MIGRATE --> PG
```

---

## Technology Stack

| Category | Selected Technologies | Purpose |
| :--- | :--- | :--- |
| **Language** | Rust (Edition 2024) | High-performance, memory-safe compiled concurrent execution. |
| **REST Edge Gateway** | Axum | High-performance REST API Gateway engine with Tower middlewares. |
| **RPC Inter-service** | Tonic & Prost | Contract-first, lightning-fast synchronous gRPC communications. |
| **Database** | PostgreSQL v17 | Safe ACID ledger persistent storage system. |
| **Database Gateway** | PgBouncer | Extreme-efficiency PostgreSQL socket connection pooler. |
| **Asynchronous Engine**| Tokio | Fully multi-threaded asynchronous task runtime. |
| **Data Interface** | SQLx | Type-safe compile-time checked SQL query execution. |
| **In-Process Caching** | Moka | Local-first LRU caching layer utilizing `Arc<Bytes>`. |
| **Distributed Caching**| Redis | Multi-database low-latency key-value cached engine. |
| **Memory Allocator** | mimalloc | Dynamically configured FFI memory manager (1000ms page decommits). |
| **Observability** | OpenTelemetry, Prometheus, Loki, Jaeger, Grafana | Comprehensive multi-dimensional tracing, log aggregating, and metrics collection. |

---

## Getting Started

### Prerequisites

Ensure the following system packages are locally configured:

*   [Docker](https://www.docker.com/) & [Docker Compose](https://docs.docker.com/compose/)
*   [Rust Toolchain](https://rustup.rs/) (v1.85+)
*   [sqlx-cli](https://github.com/launchbadge/sqlx/tree/main/sqlx-cli) for migrations.

### 1. Compile Interface Contracts

Compile the `.proto` protobuf contracts into Rust code inside the `genproto` crate:
```bash
cargo build -p genproto
```

### 2. Start Local Environment (Docker Compose)

Launch PostgreSQL, PgBouncer, 11 isolated Redis instances, and the OpenTelemetry observability stack:
```bash
docker-compose up -d
```

### 3. Run Database Migrations

Deploy the SQL database schemas:
```bash
sqlx migrate run
```

### 4. Seed Database Entities

Inject Go-aligned test entities (40 users, 40 cards, 40 merchants, 40 transactions with 20 active / 20 soft-deleted splits) directly into your database:
```bash
psql -h localhost -p 5432 -U postgres -d payment_gateway -f migrations/seeder.sql
```

### 5. Start Services Locally

You can start services individually using Cargo, or run them all simultaneously using the provided automated runner script.

#### Option A: Run All Services Simultaneously (Recommended)

An automated bash runner script `run-local-services.sh` is provided in the root directory. This script compiles the Protobuf bindings, builds all binaries in the workspace, and runs all 11 domain and API gateway services in the background, redirecting their logs to `./logs/local/`.

To launch all services at once:
```bash
chmod +x run-local-services.sh
./run-local-services.sh
```

To view logs for a specific service (e.g., `auth-service`):
```bash
tail -f ./logs/local/auth.log
```

To stop all background services, simply press `Ctrl+C` in the terminal where the script is running.

#### Option B: Run Services Individually

Run any service using Cargo:
```bash
# Example: Run the auth service
cargo run --package auth

# Example: Run the Axum API gateway
cargo run --package apigateway
```

---

## Port Map Registry

| Application/Service | Port Configuration / URL |
| :--- | :--- |
| **REST API Gateway Edge** | [http://localhost/api/*](http://localhost/api/*) |
| **API Gateway Ingress Node** | [http://localhost:5000](http://localhost:5000) |
| **Grafana Dashboard Portal** | [http://localhost:3000](http://localhost:3000) *(Credentials: `admin`/`admin`)* |
| **Prometheus Telemetry** | [http://localhost:9090](http://localhost:9090) |
| **Jaeger Distributed Tracing** | [http://localhost:16686](http://localhost:16686) |
| **PgBouncer Gateway Node** | `localhost:6432` |
| **PostgreSQL Database Engine** | `localhost:5432` |

---

## Workspace Directory Tree

```
example-payment-gateway-sqlx/
├── proto/                          # Protobuf contracts (12 domains)
├── crates/                         # Isolated functional business domains
│   ├── apigateway/                 #   Unified REST API Gateway (Axum)
│   ├── auth/                       #   Identity authentication engine
│   ├── user/                       #   User profiles administration
│   ├── role/                       #   RBAC authorization configurations
│   ├── merchant/                   #   Merchants registration
│   ├── card/                       #   Debit & VCC virtual logs
│   ├── saldo/                      #   Real-time balance records
│   ├── topup/                      #   Funding balance processor
│   ├── transaction/                #   Central audit ledger service
│   ├── transfer/                   #   P2P funding transfer engine
│   ├── withdraw/                   #   Outbound settlement handler
│   ├── genproto/                   #   Tonic/Prost gRPC protobuf bindings
│   └── shared/                     #   Shared modules (FFI allocator, moka cache, resilience)
├── migrations/                     # Database lifecycle scripts
├── deployments/
│   ├── local/                      #   Docker compose infrastructure scripts
│   └── kubernetes/                 #   Production K8s manifests
└── observability/                  #   Telemetry pipeline yaml profiles (Loki, OTEL)
```

---

## Monitoring and Visualizations

### Distributed Tracing Correlation
![Jaeger Tracing Flow](./images/jaeger.png)

### Infrastructure Telemetry
![System Telemetry Overflow](./images/node-exporter.png)

### Service-Specific Telemetry
**Memory Utilization**
![Memory Profile](./images/memory_allocation.png)

**Digital Wallet Analytics**
![Wallet Metrics](./images/SaldoService.png)

**Transaction Engine Performance**
![Transaction Orchestration](./images/TransactionService.png)

---

## License

This project is open-sourced under the MIT License for educational and development purposes.

---

<p align="center">
  Built with Rust, Axum, Tonic, SQLx, and a passion for high-performance modular monoliths.
</p>