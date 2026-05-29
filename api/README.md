# 🚀 Shappay — Secure NQR Payment Backend

Shappay is a high-performance, CBN-compliant backend for bank QR code transactions in Nigeria. Built with **Rust**, **Axum**, and **SQLx**, it implements the EMVCo NQR specification for secure and seamless interbank transfers.

---

## 🛠 Prerequisites

Ensure you have the following installed on your machine:
- **Rust** (Latest stable)
- **Docker & Docker Desktop**
- **SQLx CLI** (for database migrations)

---

## 🚦 Getting Started

### 1. Start Infrastructure
Launch the database, cache, and message broker using Docker (from the project root):
```bash
docker-compose -f ../docker-compose.dev.yml up -d
```

### 2. Configure Environment
Ensure your `.env` file is set up:
```bash
cp .env.example .env
```

### 3. Setup Database
Create the database and apply CBN-compliant migrations:
```bash
sqlx database create
sqlx migrate run
```

### 4. Run the API
Start the development server:
```bash
cargo run
# Or with auto-reload (requires cargo-watch):
cargo watch -x run
```

The API will be live at `http://localhost:8080`.

---

## 📡 Key Endpoints

| Method | Endpoint | Description |
| :--- | :--- | :--- |
| `GET` | `/api/v1/health` | Service health check |
| `POST` | `/api/v1/auth/register` | Create new user & wallet |
| `POST` | `/api/v1/qr/static` | Generate user's Static NQR |
| `POST` | `/api/v1/qr/scan` | Decode & validate scanned QR |
| `POST` | `/api/v1/transactions` | Initiate NIP transfer (PIN required) |

---

## 🛡 Security & Compliance
- **NQR Compliant**: Fully implements Nigeria Quick Response Code Specification.
- **CBN Tiered KYC**: Automated daily and balance limit enforcement.
- **ACID Compliant**: Transaction integrity via PostgreSQL row-level locking.
- **Immutable Auditing**: Append-only logs for AML/CFT regulatory requirements.

---

## 📖 Architecture
For detailed technical documentation, including data models and service flows, see the [shappay_architecture.md](../.gemini/antigravity/brain/63564661-c9ce-456f-99e9-25f1af6cc295/artifacts/shappay_architecture.md) in the artifacts directory.
