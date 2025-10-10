# Tech Document: MIT OCW Offline

## Architecture Overview

MIT OCW Offline is a cross-platform desktop application built using the Tauri framework, combining a React-based frontend with a Rust backend for optimal performance, security, and native capabilities.

### Architecture Pattern
**Hybrid Desktop Application**
- Frontend: Modern web technologies (React + TypeScript)
- Backend: Native Rust runtime
- Communication: Tauri IPC bridge
- Data Storage: SQLite database (via sqlx)

## Technology Stack

### Frontend Technologies

#### Core Framework
- **React 19.1.0** - UI library for component-based architecture
  - Functional components with hooks
  - Modern concurrent features
  - Strict mode enabled for development

#### Language & Type System
- **TypeScript 5.8.3** - Static typing for JavaScript
  - Strict mode enabled
  - ES2020 target
  - Bundler module resolution
  - React JSX transformation

#### Build Tools
- **Vite 7.0.4** - Next-generation frontend build tool
  - Fast HMR (Hot Module Replacement)
  - Optimized production builds
  - Plugin: `@vitejs/plugin-react` for React Fast Refresh
  - Fixed port (1420) for Tauri integration

#### State Management
- **React Context API** - For theme management
  - ThemeContext for light/dark mode
  - No external state management library (intentional simplicity)

#### Styling
- **CSS-in-JS (Inline Styles)** - Component-scoped styling
  - CSS custom properties for theming
  - Responsive design patterns
  - No external CSS framework (custom implementation)

#### Code Quality
- **ESLint 9.36.0** - JavaScript/TypeScript linter
  - TypeScript ESLint parser and plugins
  - React plugin with recommended rules
  - React Hooks plugin for hooks validation
  - Strict linting rules enabled

### Backend Technologies (Rust)

#### Core Framework
- **Tauri 2.x** - Rust-powered desktop app framework
  - Native OS integration
  - Small binary size
  - Memory safe and performant
  - Cross-platform (Windows, macOS, Linux)

#### HTTP & Networking
- **Tauri Plugin HTTP 2.5.2** - HTTP client for Tauri
  - CORS-compliant requests
  - Secure network communication
  - Integration with Tauri security model
- **reqwest 0.12** - Rust HTTP client
  - Features: `json`, `stream`
  - Async request handling
  - Connection pooling

#### Data Persistence
- **sqlx 0.8** - Async SQL toolkit
  - SQLite database support
  - Compile-time query verification
  - Runtime: `tokio-rustls`
  - Type-safe queries

#### Async Runtime
- **tokio 1.x** - Asynchronous runtime
  - Features: `full` (all tokio features)
  - Multi-threaded work-stealing scheduler
  - Async I/O primitives

#### Web Scraping & Parsing
- **scraper 0.20** - HTML parsing library
  - CSS selector support
  - Built on top of html5ever
  - For extracting course materials

#### Utilities
- **serde 1.x** - Serialization framework
  - Feature: `derive` for automatic serialization
- **serde_json 1.x** - JSON serialization
- **url 2.5** - URL parsing and manipulation
- **futures 0.3** - Async primitives
- **anyhow 1.0** - Error handling
- **chrono 0.4** - Date and time handling
  - Feature: `serde` for serialization support

#### System Integration
- **Tauri Plugin Opener 2.x** - Open links in system browser
  - Secure external URL handling

### Package Management
- **pnpm 10.12.1** - Fast, disk space efficient package manager
  - Symlinked node_modules structure
  - Workspace support ready

### External Dependencies

#### MIT OCW Integration
- **MIT OCW API** - Official REST API
  - Base URL: `https://open.mit.edu/api/v0`
  - Endpoints: courses listing, search, details
  - Pagination support (offset/limit)
  - JSON responses

#### Custom SDK
- **ocw-sdk 0.2.0** - Custom TypeScript SDK
  - Source: GitHub repository (tupe12334/ocw-sdk)
  - Type-safe API wrapper
  - Course data models

## Architectural Decisions

### 1. Why Tauri Over Electron?
**Decision**: Use Tauri instead of Electron

**Rationale**:
- **Size**: Smaller bundle size (~3-5MB vs 100+MB)
- **Performance**: Rust backend is faster and more efficient
- **Security**: Stronger security model with explicit permissions
- **Memory**: Lower memory footprint
- **Resources**: Uses system webview instead of bundling Chromium

**Trade-offs**:
- Smaller ecosystem compared to Electron
- Requires Rust knowledge for backend development
- Platform-specific webview differences

### 2. React Without Framework
**Decision**: Use React with Vite instead of Next.js/Remix

**Rationale**:
- Desktop app doesn't need SSR or routing
- Simpler build process
- Faster development with Vite HMR
- Full control over application structure

**Trade-offs**:
- Manual setup for features frameworks provide
- No built-in routing (single-page app)

### 3. Context API Over Redux/Zustand
**Decision**: Use React Context for state management

**Rationale**:
- Small application with minimal global state
- Theme is the primary shared state
- Reduces bundle size and complexity
- Built-in to React (no dependencies)

**Trade-offs**:
- May need refactoring if state complexity grows
- No time-travel debugging
- Context re-renders can impact performance at scale

### 4. SQLite for Local Storage
**Decision**: Use SQLite via sqlx

**Rationale**:
- Robust relational database for structured data
- File-based (no server required)
- ACID compliance
- Compile-time query verification
- Fast for read-heavy workloads

**Trade-offs**:
- Single-writer limitation (acceptable for desktop app)
- Requires migration management
- Slightly more complex than key-value stores

### 5. TypeScript Strict Mode
**Decision**: Enable all strict TypeScript checks

**Rationale**:
- Catch errors at compile time
- Better IDE support and autocomplete
- Improved code maintainability
- Self-documenting code

**Trade-offs**:
- Longer initial development time
- Steeper learning curve for contributors

### 6. Inline CSS Instead of CSS Frameworks
**Decision**: Use CSS-in-JS with inline styles and CSS custom properties

**Rationale**:
- Component-scoped styles
- Dynamic theming with CSS variables
- No additional build step or dependencies
- Full TypeScript type safety

**Trade-offs**:
- More verbose than CSS utility frameworks
- No pre-built UI components
- Manual responsive design implementation

## Build & Development

### Development Workflow
```bash
# Frontend development
pnpm dev

# Full Tauri development
pnpm tauri:dev

# Type checking
tsc

# Linting
pnpm lint
pnpm lint:fix
```

### Build Process
1. **TypeScript Compilation**: `tsc` validates types
2. **Vite Build**: Bundles frontend to `dist/`
3. **Tauri Build**: Creates platform-specific binaries
4. **Bundle**: Generates installer/package for target OS

### Configuration Files
- `tauri.conf.json` - Tauri app configuration
- `Cargo.toml` - Rust dependencies and build config
- `package.json` - Node dependencies and scripts
- `tsconfig.json` - TypeScript compiler options
- `vite.config.ts` - Vite bundler configuration
- `eslint.config.js` - ESLint rules and plugins

## Security Considerations

### Tauri Security Model
- **Capabilities-based permissions** - Explicit HTTP and file system access
- **CSP** - Content Security Policy (currently null, should be configured)
- **IPC validation** - All frontend-backend communication is validated
- **No Node.js access from frontend** - Reduced attack surface

### Data Security
- Local SQLite database (not encrypted currently)
- HTTPS for all API requests
- No credentials storage in current implementation

### Recommended Improvements
1. Enable and configure CSP in `tauri.conf.json`
2. Implement SQLite encryption for sensitive data
3. Add input validation for all user inputs
4. Implement rate limiting for API requests
5. Add checksum verification for downloaded materials

## Performance Optimizations

### Current Optimizations
- Vite code splitting and tree shaking
- React 19 automatic batching
- Lazy loading of components (not yet implemented)
- SQLite indexes for fast queries (to be implemented)

### Future Optimizations
- Implement virtual scrolling for large course lists
- Background download queue management
- Incremental course updates
- Cache API responses locally
- Implement service worker for offline API caching

## Testing Strategy

### Current State
- No automated tests implemented yet

### Recommended Testing Approach
1. **Unit Tests** - Vitest for React components
2. **Integration Tests** - Tauri test harness for IPC
3. **E2E Tests** - Playwright for full application testing
4. **Rust Tests** - Cargo test for backend logic

## Development Environment

### Required Tools
- Node.js 18+ (for frontend)
- Rust 1.70+ (for Tauri backend)
- pnpm 10+ (package manager)
- Platform-specific build tools (Xcode for macOS, MSVC for Windows, etc.)

### Recommended IDE Setup
- **VS Code** with extensions:
  - Rust Analyzer
  - ESLint
  - TypeScript and JavaScript Language Features
  - Tauri
  - Better TOML
