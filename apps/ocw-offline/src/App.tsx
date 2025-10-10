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
      <div className="error-container">
        Failed to initialize database: {initError}. Please restart the app.
      </div>
    );
  }

  if (!isInitialized) {
    return (
      <div className="loading-container">
        Initializing...
      </div>
    );
  }

  return (
    <div className="app-container">
      <header className="app-header">
        <div className="app-header-content">
          <h1 className="app-title">MIT OCW Offline</h1>
          <p className="app-subtitle">
            Offline access to MIT OpenCourseWare
          </p>
        </div>
        <button
          className="theme-toggle-btn"
          onClick={toggleTheme}
          title={`Switch to ${theme === 'light' ? 'dark' : 'light'} mode`}
        >
          {theme === 'light' ? '🌙' : '☀️'}
        </button>
      </header>

      <nav className="app-nav">
        <button
          className={activeTab === 'browse' ? 'nav-tab-btn-active' : 'nav-tab-btn'}
          onClick={() => setActiveTab('browse')}
        >
          Browse Courses
        </button>
        <button
          className={activeTab === 'downloads' ? 'nav-tab-btn-active' : 'nav-tab-btn'}
          onClick={() => setActiveTab('downloads')}
        >
          My Downloads
        </button>
        <button
          className={activeTab === 'settings' ? 'nav-tab-btn-active' : 'nav-tab-btn'}
          onClick={() => setActiveTab('settings')}
        >
          Settings
        </button>
      </nav>

      <main className="app-main">
        {activeTab === 'browse' && <CourseBrowser />}
        {activeTab === 'downloads' && <DownloadManager />}
        {activeTab === 'settings' && <Settings />}
      </main>
    </div>
  );
}

export default App;
