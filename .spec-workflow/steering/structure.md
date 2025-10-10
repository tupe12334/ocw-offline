# Structure Document: MIT OCW Offline

## Project Organization

MIT OCW Offline follows a monorepo structure using pnpm workspaces, with the main application located in `apps/ocw-offline/`.

### Root Directory Structure

```
ocw-offline/
├── .claude/                 # Claude Code configuration
├── .git/                    # Git repository
├── .spec-workflow/          # Spec workflow documentation
│   ├── approvals/           # Approval requests
│   ├── archive/             # Archived specs
│   ├── specs/               # Feature specifications
│   ├── steering/            # Steering documents
│   ├── templates/           # Document templates
│   └── user-templates/      # Custom user templates
├── apps/                    # Application code
│   └── ocw-offline/         # Main Tauri application
├── node_modules/            # Dependencies
└── cspell.json              # Spell check configuration
```

## Application Structure

### Frontend Structure (`apps/ocw-offline/src/`)

```
src/
├── assets/                  # Static assets (images, icons, etc.)
├── components/              # React components
│   ├── CourseBrowser.tsx    # Course browsing and search UI
│   ├── DownloadManager.tsx  # Download management UI
│   └── Settings.tsx         # Settings and preferences UI
├── contexts/                # React context providers
│   └── ThemeContext.tsx     # Theme state management
├── App.tsx                  # Root application component
├── App.css                  # Global styles and CSS variables
├── main.tsx                 # Application entry point
├── ocwClient.ts             # MIT OCW API client
├── types.ts                 # TypeScript type definitions
└── vite-env.d.ts            # Vite environment types
```

### Backend Structure (`apps/ocw-offline/src-tauri/`)

```
src-tauri/
├── capabilities/            # Tauri capability definitions
├── gen/                     # Generated Tauri code
│   └── schemas/             # JSON schemas
├── icons/                   # Application icons
├── src/                     # Rust source code
│   ├── db.rs                # Database operations (SQLite)
│   ├── downloader.rs        # File download functionality
│   ├── scraper.rs           # Web scraping for course data
│   ├── lib.rs               # Library entry point & Tauri commands
│   └── main.rs              # Application main entry
├── target/                  # Rust build output
├── build.rs                 # Build script
├── Cargo.toml               # Rust dependencies
├── Cargo.lock               # Locked Rust dependencies
└── tauri.conf.json          # Tauri configuration
```

## File Naming Conventions

### Frontend (TypeScript/React)

1. **Components**: PascalCase with `.tsx` extension
   - Example: `CourseBrowser.tsx`, `DownloadManager.tsx`
   - Component name matches filename

2. **Utilities/Modules**: camelCase with `.ts` extension
   - Example: `ocwClient.ts`, `types.ts`

3. **Styles**: Match component name with `.css` extension
   - Example: `App.css`

4. **Context Providers**: PascalCase with "Context" suffix
   - Example: `ThemeContext.tsx`

### Backend (Rust)

1. **Module files**: snake_case with `.rs` extension
   - Example: `db.rs`, `downloader.rs`, `scraper.rs`

2. **Entry points**: Standard Rust conventions
   - `lib.rs` - Library crate root
   - `main.rs` - Binary crate root

3. **Build scripts**: Standard Rust conventions
   - `build.rs` - Build script

### Configuration Files

- `package.json` - Node.js dependencies and scripts
- `tsconfig.json` - TypeScript compiler configuration
- `vite.config.ts` - Vite build configuration
- `eslint.config.js` - ESLint linting rules
- `Cargo.toml` - Rust dependencies
- `tauri.conf.json` - Tauri app configuration

## Code Organization Patterns

### Frontend Patterns

#### Component Structure

Components follow a consistent pattern:

```typescript
// 1. Imports
import { useState } from 'react';
import { Type } from '../types';

// 2. Component definition with named export
export function ComponentName() {
  // 3. State hooks
  const [state, setState] = useState();

  // 4. Effect hooks
  useEffect(() => {}, []);

  // 5. Event handlers
  const handleEvent = () => {};

  // 6. Derived state/filtering
  const filteredData = data.filter(...);

  // 7. JSX return
  return (
    <div>...</div>
  );
}
```

**Example**: `CourseBrowser.tsx:6-141`

#### Context Pattern

Context providers use a standard setup:

```typescript
// 1. Type definitions
type ContextType = { ... };

// 2. Context creation
const Context = createContext<ContextType | undefined>(undefined);

// 3. Provider component
export function Provider({ children }) {
  // State and logic
  return <Context.Provider value={...}>{children}</Context.Provider>;
}

// 4. Custom hook
export function useContext() {
  const context = useContext(Context);
  if (!context) throw new Error('...');
  return context;
}
```

**Example**: `ThemeContext.tsx:1-47`

#### Styling Pattern

Inline styles with CSS custom properties:

```typescript
<div style={{
  backgroundColor: 'var(--bg-primary)',
  color: 'var(--text-primary)',
  padding: '20px',
}}>
```

**CSS Variables** (defined in `App.css`):
- Theme-aware using `[data-theme="light"]` and `[data-theme="dark"]`
- Naming: `--{category}-{variant}` (e.g., `--bg-primary`, `--text-secondary`)

### Backend Patterns

#### Module Organization

The Rust backend uses a modular structure:

```rust
// lib.rs - Main library file
mod db;         // Database operations
mod downloader; // Download functionality
mod scraper;    // Web scraping

// Exports organized commands for Tauri
```

**Example**: `lib.rs:1-110`

#### Tauri Command Pattern

```rust
#[tauri::command]
async fn command_name(
    state: State<'_, AppState>,
    param: String,
) -> Result<ReturnType, String> {
    // 1. Lock state if needed
    let guard = state.field.lock().await;

    // 2. Validate inputs

    // 3. Perform operation

    // 4. Map errors to String
    .map_err(|e| e.to_string())?;

    // 5. Return success
    Ok(result)
}
```

**Examples**:
- `init_app` - `lib.rs:14-30`
- `download_course` - `lib.rs:53-80`

#### State Management Pattern

```rust
pub struct AppState {
    db_pool: Mutex<Option<sqlx::SqlitePool>>,
    storage_path: Mutex<PathBuf>,
}
```

- Uses `tokio::sync::Mutex` for async-safe state
- Optional DB pool (initialized lazily)
- PathBuf for cross-platform file paths

**Example**: `lib.rs:9-12`

## Directory Responsibilities

### `src/components/`

**Purpose**: Reusable UI components

**Current Components**:

1. **CourseBrowser.tsx** - Course discovery and browsing
   - Fetches courses from MIT OCW API
   - Filters by level, department, search
   - Displays course grid with download actions
   - Uses: `fetchCourses` from SDK, `invoke` for downloads

2. **DownloadManager.tsx** - Download tracking and management
   - Lists downloaded courses
   - Shows download status
   - Manages local course library

3. **Settings.tsx** - Application configuration
   - Storage path configuration
   - Theme preferences (delegated to ThemeContext)
   - Download preferences

**Pattern**: Each component is self-contained with local state management

### `src/contexts/`

**Purpose**: Global state management via React Context

**Current Contexts**:

1. **ThemeContext.tsx** - Theme management
   - Provides: `theme` (light|dark), `toggleTheme()`
   - Persists to localStorage
   - Reads system preference as default
   - Updates `data-theme` attribute on document

**Pattern**: Provider component + custom hook

### `src-tauri/src/`

**Purpose**: Rust backend modules

**Current Modules**:

1. **db.rs** - Database operations
   - SQLite connection management
   - CRUD operations for courses and content
   - Schema migrations

2. **downloader.rs** - File download
   - HTTP file downloads with progress
   - Async file I/O
   - Progress callback support

3. **scraper.rs** - Web scraping
   - Fetches MIT OCW catalog
   - Parses course pages
   - Extracts course metadata and download URLs

4. **lib.rs** - Tauri integration
   - Defines AppState
   - Registers Tauri commands
   - Application lifecycle management

5. **main.rs** - Entry point
   - Delegates to `lib::run()`

## Type Definitions

### Shared Types (`src/types.ts`)

```typescript
// Database model (with ID and timestamps)
export interface Course {
  id: number;
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
  downloaded: boolean;
  download_path: string | null;
  created_at: string;
}

// API/UI model (without DB fields)
export interface CourseInfo {
  course_id: string;
  title: string;
  department: string;
  level: string;
  url: string;
  description: string | null;
}

// Course content/materials
export interface CourseContent {
  id: number;
  course_id: number;
  content_type: string;
  title: string;
  url: string;
  file_path: string | null;
  downloaded: boolean;
  size_bytes: number | null;
}
```

**Pattern**: Separate types for:
- Database models (with ID, timestamps)
- API/transfer objects (minimal fields)
- UI display objects

## Import Conventions

### Frontend Imports

1. **React imports first**
   ```typescript
   import { useState, useEffect } from 'react';
   ```

2. **Tauri imports**
   ```typescript
   import { invoke } from '@tauri-apps/api/core';
   ```

3. **Local types**
   ```typescript
   import { CourseInfo } from '../types';
   ```

4. **Local modules**
   ```typescript
   import { fetchCourses } from '../ocwClient';
   ```

**Order**: External → Tauri → Types → Local modules

### Backend Imports

1. **Standard library**
   ```rust
   use std::path::PathBuf;
   ```

2. **External crates**
   ```rust
   use tauri::State;
   use tokio::sync::Mutex;
   ```

3. **Local modules**
   ```rust
   mod db;
   mod scraper;
   ```

**Order**: std → external → local

## State Management Strategy

### Frontend State

1. **Global State** - React Context
   - Theme (ThemeContext)
   - Future: User preferences, app settings

2. **Component State** - useState
   - UI state (loading, errors)
   - Form inputs (filters, search)
   - Local data (filtered results)

3. **Server State** - Ad-hoc
   - Fetched via Tauri commands
   - Stored in component state
   - No caching layer (future: React Query)

### Backend State

1. **Application State** - AppState struct
   - Database pool (Mutex<Option<Pool>>)
   - Storage path (Mutex<PathBuf>)

2. **Command-scoped** - Function parameters
   - Request-specific data
   - Passed from frontend via invoke

## API Communication Pattern

### Frontend → Backend (IPC)

```typescript
// Pattern: invoke(command_name, params)
import { invoke } from '@tauri-apps/api/core';

const result = await invoke<ReturnType>('command_name', {
  paramName: value,
});
```

**Examples**:
- `invoke<string>('download_course', { courseUrl })` - `CourseBrowser.tsx:27`
- `invoke('init_app')` - Initialize database
- `invoke('get_storage_path')` - Get storage location

### Backend → External API

```rust
// Pattern: reqwest for HTTP, scraper for parsing
let response = reqwest::get(url).await?;
let data: Type = response.json().await?;
```

### Frontend → External API (Direct)

```typescript
// Pattern: Tauri HTTP plugin or SDK
import { fetch } from '@tauri-apps/plugin-http';

const response = await fetch(url, options);
const data = await response.json();
```

**Example**: `ocwClient.ts:6-165` uses dynamic import for Tauri fetch

## Error Handling Patterns

### Frontend

```typescript
try {
  const result = await operation();
  // Success handling
} catch (err) {
  setError(String(err));
  // or alert(String(err))
}
```

**Pattern**:
- Catch all errors
- Convert to string for display
- Store in state or show alert

### Backend

```rust
// Pattern: Result<T, String> for Tauri commands
async fn command() -> Result<ReturnType, String> {
    operation()
        .await
        .map_err(|e| e.to_string())?;

    Ok(result)
}
```

**Pattern**:
- All Tauri commands return `Result<T, String>`
- Use `.map_err(|e| e.to_string())?` for error conversion
- `?` operator for propagation

## Testing Structure (Planned)

### Frontend Tests

```
src/
├── components/
│   ├── CourseBrowser.tsx
│   └── CourseBrowser.test.tsx    # Component tests
├── ocwClient.ts
└── ocwClient.test.ts             # Module tests
```

### Backend Tests

```
src-tauri/src/
├── db.rs
└── db/
    └── tests.rs                   # Module tests
```

**Or inline**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name() { ... }
}
```

## Build Artifacts

### Frontend Build Output

```
dist/
├── index.html
├── assets/
│   ├── index-{hash}.js      # Bundled JavaScript
│   └── index-{hash}.css     # Bundled CSS
└── ...
```

**Generated by**: Vite (`vite build`)

### Backend Build Output

```
src-tauri/target/
├── debug/                   # Development builds
├── release/                 # Production builds
└── {platform}/              # Platform-specific builds
    └── ocw-offline          # Executable
```

**Generated by**: Cargo (via Tauri CLI)

## Development Workflow

### Starting Development

```bash
# Terminal 1: Frontend only
pnpm dev

# Terminal 2: Full stack (Tauri + Frontend)
pnpm tauri:dev
```

### Code Quality Checks

```bash
# Type checking
tsc

# Linting
pnpm lint
pnpm lint:fix

# Formatting (if added)
pnpm format
```

### Building for Production

```bash
# Frontend build
pnpm build

# Tauri bundle (includes frontend build)
pnpm tauri build
```

## Coding Conventions

### TypeScript/React

1. **Functional Components** - Always use function components, never class components
2. **Named Exports** - Use named exports for components: `export function Component()`
3. **Type Annotations** - Always annotate function parameters and state
4. **Hooks** - Follow Rules of Hooks (only at top level, only in components/hooks)
5. **Event Handlers** - Prefix with `handle`: `handleClick`, `handleSubmit`
6. **Async Functions** - Use async/await, not promises
7. **Destructuring** - Destructure props and common values

### Rust

1. **Async** - Use async/await with tokio runtime
2. **Error Handling** - Use `Result<T, E>` and `?` operator
3. **Naming** - snake_case for functions/variables, PascalCase for types
4. **Ownership** - Follow Rust ownership rules strictly
5. **Documentation** - Document public APIs with `///`
6. **Safety** - Avoid `unwrap()` in production code, use proper error handling

### General

1. **Formatting** - Use default formatters (prettier for TS, rustfmt for Rust)
2. **Comments** - Comment complex logic, not obvious code
3. **Git Commits** - Use conventional commits format when possible
4. **File Size** - Keep files under 300 lines when possible

## Performance Considerations

### Frontend

1. **Lazy Loading** - Not yet implemented (future: React.lazy())
2. **Memoization** - Not yet used (future: useMemo, useCallback)
3. **Virtual Scrolling** - Not implemented (future: react-window)
4. **Bundle Size** - Vite tree-shaking enabled

### Backend

1. **Connection Pooling** - SQLite pool via sqlx
2. **Async I/O** - All I/O operations are async
3. **Streaming** - File downloads support streaming
4. **Caching** - Not yet implemented (future: in-memory cache)

## Future Structure Improvements

1. **Add `src/hooks/`** - Custom React hooks
2. **Add `src/utils/`** - Shared utility functions
3. **Add `src/constants/`** - Application constants
4. **Add `src/__tests__/`** - Test files
5. **Add `src-tauri/src/models/`** - Rust data models
6. **Add `src-tauri/src/services/`** - Business logic layer
7. **Add `docs/`** - User and developer documentation
8. **Add `.github/workflows/`** - CI/CD pipelines
