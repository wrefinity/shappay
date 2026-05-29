# 🏦 Shappay — Advanced Project Architecture
> QR Code Bank Account Scanner & Transaction Platform  
> Stack: **Rust · Axum · SQLx · PostgreSQL · Redis · React Native (Mobile) · Next.js (Dashboard)**

---

## 🧠 Architectural Philosophy

| Concern | Decision |
|---|---|
| **Backend** | Rust (Axum) — zero-cost abstractions, memory safety, extreme throughput |
| **ORM** | SQLx — compile-time checked queries, async-first, no magic |
| **Database** | PostgreSQL — ACID compliant, ideal for financial transactions |
| **Cache / Session** | Redis — JWT blocklist, rate limiting, idempotency keys |
| **Message Queue** | RabbitMQ / Kafka — async transaction events, notifications |
| **Mobile** | React Native (Expo) — QR scanner + NFC integration |
| **Admin Dashboard** | Next.js 14 (App Router) |
| **Auth** | JWT (access + refresh) + TOTP 2FA |
| **QR Standard** | ISO 20022 / CBN NQR (Nigeria Quick Response) |
| **Monorepo** | Turborepo |

---

## 📁 Root Monorepo Structure

```
shappay/
├── apps/
│   ├── api/                    ← Rust/Axum backend
│   ├── mobile/                 ← React Native (Expo) — QR scanner app
│   └── dashboard/              ← Next.js 14 — Admin + merchant web portal
│
├── packages/
│   ├── ui/                     ← Shared UI components (web)
│   ├── types/                  ← Shared TypeScript types (mobile/dashboard)
│   └── qr-codec/               ← QR encoding/decoding logic (shared lib)
│
├── infra/
│   ├── docker/
│   │   ├── Dockerfile.api
│   │   ├── Dockerfile.dashboard
│   │   └── Dockerfile.nginx
│   ├── nginx/
│   │   └── nginx.conf
│   ├── k8s/                    ← Kubernetes manifests (production)
│   │   ├── api-deployment.yaml
│   │   ├── postgres-statefulset.yaml
│   │   └── redis-deployment.yaml
│   └── terraform/              ← IaC (AWS/GCP)
│
├── scripts/
│   ├── seed.sh
│   ├── migrate.sh
│   └── gen-keys.sh
│
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── deploy.yml
│
├── docker-compose.yml
├── docker-compose.dev.yml
├── turbo.json
├── .env.example
└── README.md
```

---

## 🦀 `apps/api/` — Rust Backend (Axum + SQLx)

```
apps/api/
├── Cargo.toml
├── Cargo.lock
├── .env
├── .env.example
├── build.rs                        ← compile-time env checks
│
├── migrations/                     ← SQLx migrations (versioned SQL)
│   ├── 20260101000001_create_users.sql
│   ├── 20260101000002_create_accounts.sql
│   ├── 20260101000003_create_transactions.sql
│   ├── 20260101000004_create_qr_codes.sql
│   ├── 20260101000005_create_wallets.sql
│   ├── 20260101000006_create_audit_logs.sql
│   ├── 20260101000007_create_notifications.sql
│   └── 20260101000008_create_kyc.sql
│
└── src/
    ├── main.rs                     ← entry point, bootstrap
    ├── lib.rs                      ← shared re-exports
    ├── startup.rs                  ← App builder, router assembly
    │
    ├── config/
    │   ├── mod.rs
    │   ├── app.rs                  ← AppConfig struct (env vars)
    │   ├── database.rs             ← PgPool setup + health check
    │   └── redis.rs                ← Redis connection pool
    │
    ├── routes/
    │   ├── mod.rs                  ← master router (v1 prefix)
    │   ├── auth.rs
    │   ├── users.rs
    │   ├── accounts.rs
    │   ├── qr.rs                   ← QR generation + resolution
    │   ├── transactions.rs
    │   ├── wallets.rs
    │   ├── kyc.rs
    │   ├── webhooks.rs             ← bank/payment provider callbacks
    │   └── admin.rs
    │
    ├── handlers/                   ← thin HTTP layer (extract → call service → respond)
    │   ├── mod.rs
    │   ├── auth_handler.rs
    │   ├── user_handler.rs
    │   ├── account_handler.rs
    │   ├── qr_handler.rs
    │   ├── transaction_handler.rs
    │   ├── wallet_handler.rs
    │   ├── kyc_handler.rs
    │   ├── webhook_handler.rs
    │   └── admin_handler.rs
    │
    ├── services/                   ← business logic layer
    │   ├── mod.rs
    │   ├── auth_service.rs         ← register, login, refresh, 2FA
    │   ├── user_service.rs
    │   ├── account_service.rs      ← link bank account, resolve account name
    │   ├── qr_service.rs           ← generate QR, decode QR, validate payload
    │   ├── transaction_service.rs  ← initiate, verify, reverse, history
    │   ├── wallet_service.rs       ← balance, fund, withdraw
    │   ├── kyc_service.rs          ← BVN/NIN verification, document upload
    │   ├── notification_service.rs ← push, email, SMS
    │   └── audit_service.rs        ← write-only audit log
    │
    ├── repositories/               ← SQLx queries (typed, compile-checked)
    │   ├── mod.rs
    │   ├── user_repository.rs
    │   ├── account_repository.rs
    │   ├── qr_repository.rs
    │   ├── transaction_repository.rs
    │   ├── wallet_repository.rs
    │   ├── kyc_repository.rs
    │   └── audit_repository.rs
    │
    ├── models/                     ← domain structs (DB ↔ Rust)
    │   ├── mod.rs
    │   ├── user.rs
    │   ├── account.rs
    │   ├── qr_code.rs
    │   ├── transaction.rs
    │   ├── wallet.rs
    │   ├── kyc.rs
    │   ├── audit_log.rs
    │   └── notification.rs
    │
    ├── dto/                        ← request/response payloads (serde)
    │   ├── mod.rs
    │   ├── auth_dto.rs             ← RegisterRequest, LoginRequest, TokenResponse
    │   ├── account_dto.rs          ← LinkAccountRequest, AccountNameResponse
    │   ├── qr_dto.rs               ← QrGenerateRequest, QrScanResponse
    │   ├── transaction_dto.rs      ← InitiateTransferRequest, TransactionResponse
    │   └── wallet_dto.rs
    │
    ├── middleware/
    │   ├── mod.rs
    │   ├── auth.rs                 ← JWT extractor middleware
    │   ├── rate_limit.rs           ← Redis-backed sliding window
    │   ├── idempotency.rs          ← prevent duplicate transactions
    │   ├── request_id.rs           ← X-Request-ID injection
    │   └── audit.rs                ← auto-log all mutating requests
    │
    ├── errors/
    │   ├── mod.rs
    │   ├── app_error.rs            ← AppError enum → HTTP response
    │   └── codes.rs                ← machine-readable error codes
    │
    ├── utils/
    │   ├── mod.rs
    │   ├── crypto.rs               ← argon2 hashing, TOTP
    │   ├── jwt.rs                  ← issue, verify, revoke tokens
    │   ├── qr_codec.rs             ← QR encode/decode, NQR spec
    │   ├── pagination.rs
    │   └── validators.rs           ← account number, BVN, amount validators
    │
    └── telemetry/
        ├── mod.rs
        ├── tracing.rs              ← OpenTelemetry + tracing-subscriber
        └── metrics.rs              ← Prometheus metrics endpoint
```

---

## 📱 `apps/mobile/` — React Native (Expo)

```
apps/mobile/
├── app/
│   ├── (auth)/
│   │   ├── login.tsx
│   │   ├── register.tsx
│   │   └── verify-otp.tsx
│   ├── (tabs)/
│   │   ├── home.tsx
│   │   ├── scan.tsx            ← QR scanner (expo-camera + expo-barcode-scanner)
│   │   ├── history.tsx
│   │   └── profile.tsx
│   ├── transaction/
│   │   ├── confirm.tsx         ← show decoded account details, enter amount
│   │   ├── pin.tsx             ← transaction PIN entry
│   │   └── receipt.tsx
│   └── _layout.tsx
│
├── components/
│   ├── QrScanner.tsx
│   ├── QrGenerator.tsx         ← display own QR code
│   ├── TransactionCard.tsx
│   ├── PinPad.tsx
│   └── BiometricPrompt.tsx
│
├── stores/                     ← Zustand state
│   ├── authStore.ts
│   ├── transactionStore.ts
│   └── walletStore.ts
│
├── hooks/
│   ├── useQrScanner.ts
│   ├── useTransaction.ts
│   └── useBiometrics.ts
│
├── services/
│   └── api.ts                  ← Axios/fetch wrapper (typed)
│
└── constants/
    └── qr.ts                   ← QR payload schema constants
```

---

## 🖥️ `apps/dashboard/` — Next.js 14 (Admin / Merchant)

```
apps/dashboard/
├── src/
│   ├── app/
│   │   ├── (auth)/
│   │   │   └── login/
│   │   ├── dashboard/
│   │   │   ├── transactions/
│   │   │   ├── users/
│   │   │   ├── kyc-queue/
│   │   │   ├── qr-manager/
│   │   │   └── analytics/
│   │   └── layout.tsx
│   ├── components/
│   │   ├── charts/
│   │   ├── tables/
│   │   └── qr/
│   └── lib/
│       └── api.ts
```

---

## 🗄️ Database Schema Overview

```sql
-- Core tables
users           (id, email, phone, password_hash, pin_hash, role, 2fa_secret, ...)
accounts        (id, user_id, bank_code, account_number, account_name, is_primary, ...)
wallets         (id, user_id, balance, currency, locked_balance, ...)
qr_codes        (id, user_id, account_id, payload, qr_type, is_active, expires_at, ...)
transactions    (id, sender_id, receiver_id, amount, currency, reference, status,
                 source_account, dest_account, narration, metadata, ...)
kyc_records     (id, user_id, bvn, nin, document_type, document_url, status, ...)
audit_logs      (id, user_id, action, resource, payload, ip, user_agent, created_at)
notifications   (id, user_id, type, channel, payload, read_at, ...)
```

---

## 🔐 Security Architecture

| Layer | Mechanism |
|---|---|
| Auth | JWT (15min access + 7d refresh, Redis blocklist) |
| Transaction | 6-digit PIN + optional biometric (device-bound) |
| 2FA | TOTP (Google Authenticator compatible) |
| Rate Limiting | Redis sliding window per IP + per user |
| Idempotency | UUID key required on all `POST /transactions` |
| Audit | Immutable write-only audit log for all mutations |
| Encryption | AES-256-GCM for PII at rest, TLS 1.3 in transit |
| QR Payload | HMAC-signed, short-lived (configurable TTL) |

---

## ⚡ Setup Commands

### 1. Bootstrap the Rust API

```bash
# Create workspace
mkdir -p shappay/apps/api && cd shappay/apps/api

# Init Rust project
cargo init --name shappay-api

# Install sqlx-cli (compile-time query checking)
cargo install sqlx-cli --no-default-features --features native-tls,postgres

# Add dependencies to Cargo.toml (see below)
```

### `Cargo.toml` Dependencies

```toml
[package]
name = "shappay-api"
version = "0.1.0"
edition = "2021"

[dependencies]
# Web framework
axum = { version = "0.7", features = ["macros", "multipart"] }
axum-extra = { version = "0.9", features = ["typed-header"] }
tower = { version = "0.4", features = ["full"] }
tower-http = { version = "0.5", features = ["cors", "trace", "request-id", "compression-gzip"] }
tokio = { version = "1", features = ["full"] }
hyper = { version = "1", features = ["full"] }

# Database
sqlx = { version = "0.7", features = ["runtime-tokio-native-tls", "postgres", "uuid", "chrono", "bigdecimal", "json", "migrate"] }

# Redis
redis = { version = "0.24", features = ["tokio-comp", "connection-manager"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Auth / Crypto
jsonwebtoken = "9"
argon2 = "0.5"
totp-rs = "5"
aes-gcm = "0.10"
rand = "0.8"
hmac = "0.12"
sha2 = "0.10"

# QR Code
qrcode = "0.13"
image = "0.24"
base64 = "0.21"

# Validation
validator = { version = "0.17", features = ["derive"] }

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
opentelemetry = "0.21"
opentelemetry-otlp = "0.14"
metrics = "0.22"
metrics-exporter-prometheus = "0.13"

# Utils
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
bigdecimal = { version = "0.4", features = ["serde"] }
thiserror = "1"
anyhow = "1"
config = "0.13"
dotenvy = "0.15"
reqwest = { version = "0.11", features = ["json", "rustls-tls"] }

[dev-dependencies]
axum-test = "14"
fake = { version = "2", features = ["derive"] }
tokio = { version = "1", features = ["test-util"] }
```

### 2. Database + Infra (Docker Compose)

```bash
# From shappay/ root
cat > docker-compose.dev.yml << 'EOF'
version: "3.9"
services:
  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_USER: shappay
      POSTGRES_PASSWORD: shappay_secret
      POSTGRES_DB: shappay_db
    ports: ["5432:5432"]
    volumes: [pgdata:/var/lib/postgresql/data]

  redis:
    image: redis:7-alpine
    ports: ["6379:6379"]
    command: redis-server --requirepass redis_secret

  rabbitmq:
    image: rabbitmq:3-management-alpine
    ports: ["5672:5672", "15672:15672"]
    environment:
      RABBITMQ_DEFAULT_USER: shappay
      RABBITMQ_DEFAULT_PASS: rabbit_secret

volumes:
  pgdata:
EOF

docker compose -f docker-compose.dev.yml up -d
```

### 3. Run Migrations

```bash
cd apps/api

# Set DATABASE_URL in .env
echo 'DATABASE_URL=postgres://shappay:shappay_secret@localhost:5432/shappay_db' > .env

# Create and run migrations
sqlx database create
sqlx migrate run

# Prepare offline mode (for CI — embeds query metadata)
cargo sqlx prepare
```

### 4. Bootstrap Monorepo (Turborepo)

```bash
cd shappay/
npx -y create-turbo@latest ./ --skip-install
npm install
```

### 5. Mobile App (Expo)

```bash
cd apps/mobile
npx -y create-expo-app@latest ./ --template blank-typescript
npx expo install expo-camera expo-barcode-scanner expo-local-authentication
```

### 6. Dashboard (Next.js)

```bash
cd apps/dashboard
npx -y create-next-app@latest ./ --typescript --tailwind --app --no-src-dir
```

---

## 🔄 Transaction Flow (QR Scan → Settlement)

```mermaid
sequenceDiagram
    participant M as Mobile App
    participant API as Rust API
    participant Cache as Redis
    participant DB as PostgreSQL
    participant MQ as RabbitMQ
    participant BNK as Bank Provider

    M->>API: POST /qr/scan (raw QR payload)
    API->>Cache: Check QR validity + TTL
    API->>BNK: Resolve account name (NIBSS/NIP)
    API-->>M: AccountNameResponse {name, bank, number}

    M->>API: POST /transactions/initiate (amount, pin, idempotencyKey)
    API->>Cache: Check idempotency key
    API->>DB: BEGIN TRANSACTION
    API->>DB: Debit sender wallet (lock row)
    API->>BNK: Initiate NIP transfer
    API->>DB: Insert transaction (status=PENDING)
    API->>DB: COMMIT
    API->>MQ: Publish TransactionInitiated event
    MQ->>API: Webhook consumer (bank callback)
    API->>DB: Update transaction status (SUCCESS/FAILED)
    API->>M: Push notification (FCM/APNs)
```

---

## 🚀 Development Quickstart (Single Command)

```bash
# From shappay/apps/api
cargo watch -x "run --bin shappay-api"

# Install cargo-watch first:
cargo install cargo-watch
```

---

## 📊 Environment Variables (`.env.example`)

```env
# App
APP_ENV=development
APP_PORT=8080
APP_URL=http://localhost:8080

# Database
DATABASE_URL=postgres://shappay:shappay_secret@localhost:5432/shappay_db
DATABASE_MAX_CONNECTIONS=20

# Redis
REDIS_URL=redis://:redis_secret@localhost:6379

# JWT
JWT_ACCESS_SECRET=your-256-bit-secret
JWT_REFRESH_SECRET=your-other-256-bit-secret
JWT_ACCESS_EXPIRY_SECS=900
JWT_REFRESH_EXPIRY_SECS=604800

# QR
QR_HMAC_SECRET=your-qr-signing-secret
QR_TTL_SECONDS=300

# External (Bank APIs)
NIBSS_BASE_URL=https://api.nibss-plc.com.ng
NIBSS_API_KEY=xxx

# Observability
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
RUST_LOG=shappay_api=debug,tower_http=debug
```
