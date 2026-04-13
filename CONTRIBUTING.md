# 🤝 Contributing to Rungo Backend

## Getting Started

### Prerequisites
- Rust 1.75+ (install from https://rustup.rs/)
- MongoDB 6.0+ (Docker: `docker run -d -p 27017:27017 mongo:7.0`)
- Git

### Initial Setup

```bash
# Clone repository
git clone <repo-url>
cd backend

# Create .env.local for development
cp app/.env.example app/.env.local

# Edit .env.local with your local settings
# Ensure DB_URI points to your MongoDB instance

# Build project
cargo build

# Run tests
cargo test

# Start development server
cargo run

# Server runs at http://localhost:8000
# Check health: curl http://localhost:8000/health
```

### Development Workflow

```bash
# Always work on a feature branch
git checkout -b feature/your-feature-name

# Keep code clean - format before committing
cargo fmt

# Run linter
cargo clippy --all-targets --all-features

# Run tests
cargo test

# Check for security vulnerabilities
cargo audit

# Before pushing, ensure all pass
cargo build --release
```

---

## Project Structure

```
backend/
├── app/                    # Main HTTP server
│   └── src/
│       └── main.rs        # Entry point, server setup
├── auth/                   # Authentication module
│   ├── handler/           # Request handlers
│   ├── models/            # Data models
│   ├── service/           # Business logic
│   ├── store/             # Database operations
│   └── utils/             # Helper functions
├── listings/              # Listings module
├── agencies/              # Agencies module
├── database/              # MongoDB connection
├── middleware/            # Shared middleware
├── utils/                 # Shared utilities
├── Cargo.toml            # Workspace configuration
└── PRODUCTION_DEPLOYMENT_GUIDE.md
```

### Module Architecture

Each module follows this pattern:
- `handler/` - HTTP request handlers
- `models/` - Data structures and DTOs
- `service/` - Business logic
- `store/` - Database operations
- `utils/` - Module-specific utilities
- `routes.rs` - Route definitions
- `lib.rs` - Module entry point with docs

---

## Common Tasks

### Adding a New Handler

```rust
// 1. Create handler file (listings/src/handler/search.rs)
use actix_web::{HttpResponse, web};
use crate::routes::AppState;
use utils::response::ApiResponse;

/// Search listings by query
pub async fn search_listings(
    state: web::Data<AppState>,
    query: web::Query<SearchQuery>,
) -> Result<HttpResponse, ListingError> {
    // Validate input
    utils::validation::validate_non_empty("q", &query.q)?;

    // Get data
    let results = state.listings.search(&query.q)?;

    // Return response
    Ok(HttpResponse::Ok().json(
        ApiResponse::success_data("Search complete", results)
    ))
}

// 2. Register in routes.rs
pub fn init_routes(cfg: &mut web::ServiceConfig, ...) {
    cfg.route("/listings/search", web::get().to(search_listings));
}
```

### Adding Validation

```rust
// 1. Add validator function to utils/src/validation.rs
pub fn validate_search_query(query: &str) -> ValidationResult<()> {
    if query.is_empty() {
        return Err(ValidationError {
            field: "query".to_string(),
            message: "Search query cannot be empty".to_string(),
        });
    }
    // ... more validation
    Ok(())
}

// 2. Use in handler
validate_search_query(&req.q)?;
```

### Adding Database Operations

```rust
// 1. Define in models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Listing {
    pub id: ObjectId,
    pub title: String,
    // ... fields
}

// 2. Implement store interface
impl ListingStore {
    pub fn search(&self, query: &str) -> Result<Vec<Listing>, Error> {
        let filter = doc! {
            "title": { "$regex": query, "$options": "i" }
        };
        self.collection
            .find(filter, None)?
            .collect::<Vec<_>>()
    }
}

// 3. Use in service
impl ListingService {
    pub fn search(&self, query: &str) -> Result<Vec<Listing>, Error> {
        self.store.search(query)
    }
}
```

### Adding Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_search_query_validation() {
        assert!(validate_search_query("apartment").is_ok());
        assert!(validate_search_query("").is_err());
    }

    #[actix_web::test]
    async fn test_search_endpoint() {
        let server = test_server().await;
        let resp = server
            .get("/listings/search?q=apartment")
            .send()
            .await;
        
        assert_eq!(resp.status(), 200);
    }
}
```

---

## Code Style Guide

### Naming Conventions

```rust
// Modules: snake_case
mod authentication_handler;

// Functions & methods: snake_case
fn handle_login() {}

// Structs & enums: PascalCase
struct UserRequest { }
enum AuthError { }

// Constants: SCREAMING_SNAKE_CASE
const MAX_RETRIES: u32 = 3;

// Private functions: prefix with _
fn _internal_helper() {}
```

### Documentation

```rust
/// Brief description (one line)
///
/// Longer description explaining the function's behavior,
/// side effects, and important details.
///
/// # Arguments
///
/// * `user_id` - The MongoDB ObjectId of the user
///
/// # Returns
///
/// Returns `Ok(user)` if found, `Err(UserNotFound)` if not found
///
/// # Example
///
/// ```ignore
/// let user = find_user(&user_id)?;
/// ```
pub fn find_user(user_id: &ObjectId) -> Result<User, Error> {
    // implementation
}
```

### Error Handling

```rust
// Use Result types consistently
pub type AuthResult<T> = Result<T, AuthError>;

// Return early on errors
fn validate_user(user: &User) -> Result<(), AuthError> {
    if !user.is_verified {
        return Err(AuthError::account_not_verified());
    }
    
    if user.is_locked() {
        return Err(AuthError::account_locked());
    }
    
    Ok(())
}
```

### Comments

```rust
// Use comments sparingly - prefer self-documenting code
let age = current_year - birth_year;  // Clear without comment

// Use comments for WHY, not WHAT
// Rate limit per IP address to prevent brute-force attacks
limiter.check_rate(ip_address)?;
```

---

## Testing

### Unit Tests

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p auth

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_password_validation
```

### Integration Tests

```bash
# Run integration tests
cargo test --test '*' 

# With logging
RUST_LOG=debug cargo test -- --nocapture
```

### Test Data

```rust
// Use builder pattern for test data
fn create_test_user() -> User {
    User {
        id: ObjectId::new(),
        email: Some("test@example.com".to_string()),
        is_verified: true,
        is_active: true,
        password_hash: Hash::argon2("password").unwrap().to_string(),
        // ... other fields
    }
}
```

---

## Debugging

### Enable Debug Logging

```bash
# Full debug logging
RUST_LOG=debug cargo run

# Debug specific modules
RUST_LOG=auth=debug,listings=debug cargo run

# With timestamps
RUST_LOG=debug,Rungo=trace cargo run 2>&1 | tee debug.log
```

### Using Git Blame

```bash
# See who changed what
git blame src/auth/handler/login.rs

# With copy/move detection
git blame -C src/auth/handler/login.rs
```

### Performance Profiling

```bash
# Build with profiling symbols
cargo build --release

# Use perf (Linux)
perf record ./target/release/app
perf report

# Flamegraph
cargo install flamegraph
cargo flamegraph
```

---

## Git Workflow

### Branch Naming

```
feature/   - New features (feature/user-registration)
bugfix/    - Bug fixes (bugfix/cors-headers)
hotfix/    - Production fixes (hotfix/jwt-validation)
docs/      - Documentation (docs/auth-guide)
refactor/  - Code refactoring (refactor/error-handling)
```

### Commit Messages

```
Format: <type>(<scope>): <subject>

Examples:
- feat(auth): add JWT token refresh endpoint
- fix(listings): prevent listing from showing after deletion
- docs(api): add API documentation
- refactor(core): simplify error handling
- test(auth): add password validation tests
```

### Pull Request Process

1. Create feature branch from `main`
2. Make changes following code style guide
3. Run all tests and checks:
   ```bash
   cargo fmt
   cargo clippy
   cargo test
   cargo audit
   ```
4. Commit with meaningful messages
5. Push and create PR with description
6. Request review from team leads
7. Address review comments
8. Merge when approved

### Code Review Checklist

- [ ] Code follows style guide
- [ ] All tests pass
- [ ] No security vulnerabilities introduced
- [ ] Documentation updated if needed
- [ ] Error handling is appropriate
- [ ] No hardcoded secrets or credentials
- [ ] Performance implications considered
- [ ] Database migrations tested (if applicable)

---

## Release Process

### Pre-Release Checklist

```bash
# Update version
vim Cargo.toml  # Update workspace version

# Run full test suite
cargo test --all

# Security check
cargo audit

# Build release
cargo build --release

# Generate changelog
git log v1.0.0..HEAD --oneline > CHANGELOG.md
```

### Versioning

We use Semantic Versioning (MAJOR.MINOR.PATCH):
- MAJOR: Breaking changes
- MINOR: New features (backward compatible)
- PATCH: Bug fixes (backward compatible)

Example: v1.2.3 means:
- 1 = Production release
- 2 = Added new features
- 3 = Bug fixes

---

## Troubleshooting

### Build Errors

```bash
# Clean build
cargo clean && cargo build

# Update dependencies
cargo update

# Check Rust version
rustc --version  # Should be 1.75+

# Update Rust
rustup update
```

### Database Issues

```bash
# Test MongoDB connection
mongo --eval "db.adminCommand('ping')"

# View logs
docker logs <container-id>

# Reset local database
docker rm -f <mongodb-container> && docker run -d -p 27017:27017 mongo:7.0
```

### Test Failures

```bash
# Run single test with output
cargo test test_name -- --nocapture

# Check test database state
# Tests use a separate test database

# Run tests serially (if they have race conditions)
cargo test -- --test-threads=1
```

---

## Learning Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Actix-web Documentation](https://actix.rs/docs/)
- [MongoDB Rust Driver](https://docs.rs/mongodb/latest/)
- [Tokio Runtime](https://tokio.rs/tokio/overview)
- [Serde Serialization](https://serde.rs/)

---

## Getting Help

- Check existing issues and PRs
- Review code comments and documentation
- Ask in team chat/Slack
- Create detailed GitHub issue if stuck

---

## Code of Conduct

- Be respectful and professional
- Welcome diverse perspectives
- Focus on code quality and clarity
- Help junior developers learn
- Escalate conflicts constructively
