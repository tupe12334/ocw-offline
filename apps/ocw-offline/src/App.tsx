import { useState, useEffect } from "react";
import "./App.css";
import { CourseBrowser } from "./components/CourseBrowser";
import { DownloadManager } from "./components/DownloadManager";
import { Settings } from "./components/Settings";
import { useTheme } from "./contexts/ThemeContext";

type Tab = 'browse' | 'downloads' | 'settings';

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('browse');
  const { theme, toggleTheme } = useTheme();
  const [isInitialized, setIsInitialized] = useState(false);
  const [initError, setInitError] = useState<string | null>(null);

  useEffect(() => {
    async function initializeApp() {
      try {
        // Dynamically import Tauri API to ensure it's available
        const { invoke } = await import('@tauri-apps/api/core');
        await invoke('init_app');
        setIsInitialized(true);
      } catch (error) {
        console.error('Failed to initialize app:', error);
        setInitError(String(error));
      }
    }
    initializeApp();
  }, []);

  if (initError) {
    return (
      <div style={{ padding: '20px', color: 'red' }}>
        Failed to initialize database: {initError}. Please restart the app.
      </div>
    );
  }

  if (!isInitialized) {
    return (
      <div style={{ padding: '20px' }}>
        Initializing...
      </div>
    );
  }

  return (
    <div style={{
      minHeight: '100vh',
      backgroundColor: 'var(--bg-primary)',
      color: 'var(--text-primary)',
    }}>
      <header style={{
        backgroundColor: 'var(--accent-primary)',
        color: 'var(--text-inverse)',
        padding: '20px',
        boxShadow: '0 2px 4px var(--shadow)',
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
      }}>
        <div>
          <h1 style={{ margin: 0 }}>MIT OCW Offline</h1>
          <p style={{ margin: '5px 0 0 0', opacity: 0.9 }}>
            Offline access to MIT OpenCourseWare
          </p>
        </div>
        <button
          onClick={toggleTheme}
          style={{
            backgroundColor: 'rgba(255, 255, 255, 0.2)',
            color: 'var(--text-inverse)',
            border: '1px solid rgba(255, 255, 255, 0.3)',
            borderRadius: '8px',
            padding: '10px 20px',
            cursor: 'pointer',
            fontSize: '1.2em',
            transition: 'background-color 0.3s',
          }}
          title={`Switch to ${theme === 'light' ? 'dark' : 'light'} mode`}
        >
          {theme === 'light' ? '🌙' : '☀️'}
        </button>
      </header>

      <nav style={{
        backgroundColor: 'var(--bg-secondary)',
        borderBottom: '1px solid var(--border-light)',
        padding: '0 20px',
        display: 'flex',
        gap: '5px',
      }}>
        <button
          onClick={() => setActiveTab('browse')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'browse' ? 'var(--accent-primary)' : 'transparent',
            color: activeTab === 'browse' ? 'var(--text-inverse)' : 'var(--text-secondary)',
            cursor: 'pointer',
            fontWeight: activeTab === 'browse' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
            boxShadow: 'none',
          }}
        >
          Browse Courses
        </button>
        <button
          onClick={() => setActiveTab('downloads')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'downloads' ? 'var(--accent-primary)' : 'transparent',
            color: activeTab === 'downloads' ? 'var(--text-inverse)' : 'var(--text-secondary)',
            cursor: 'pointer',
            fontWeight: activeTab === 'downloads' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
            boxShadow: 'none',
          }}
        >
          My Downloads
        </button>
        <button
          onClick={() => setActiveTab('settings')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'settings' ? 'var(--accent-primary)' : 'transparent',
            color: activeTab === 'settings' ? 'var(--text-inverse)' : 'var(--text-secondary)',
            cursor: 'pointer',
            fontWeight: activeTab === 'settings' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
            boxShadow: 'none',
          }}
        >
          Settings
        </button>
      </nav>

      <main style={{
        backgroundColor: 'var(--bg-secondary)',
        minHeight: 'calc(100vh - 150px)',
        color: 'var(--text-primary)',
      }}>
        {activeTab === 'browse' && <CourseBrowser />}
        {activeTab === 'downloads' && <DownloadManager />}
        {activeTab === 'settings' && <Settings />}
      </main>
    </div>
  );
}

export default App;
