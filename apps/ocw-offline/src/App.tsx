import { useState } from "react";
import "./App.css";
import { CourseBrowser } from "./components/CourseBrowser";
import { DownloadManager } from "./components/DownloadManager";
import { Settings } from "./components/Settings";

type Tab = 'browse' | 'downloads' | 'settings';

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('browse');

  return (
    <div style={{ minHeight: '100vh', backgroundColor: '#f5f5f5' }}>
      <header style={{
        backgroundColor: '#8B0000',
        color: 'white',
        padding: '20px',
        boxShadow: '0 2px 4px rgba(0,0,0,0.1)',
      }}>
        <h1 style={{ margin: 0 }}>MIT OCW Offline</h1>
        <p style={{ margin: '5px 0 0 0', opacity: 0.9 }}>
          Offline access to MIT OpenCourseWare
        </p>
      </header>

      <nav style={{
        backgroundColor: 'white',
        borderBottom: '1px solid #ddd',
        padding: '0 20px',
        display: 'flex',
        gap: '5px',
      }}>
        <button
          onClick={() => setActiveTab('browse')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'browse' ? '#8B0000' : 'transparent',
            color: activeTab === 'browse' ? 'white' : '#333',
            cursor: 'pointer',
            fontWeight: activeTab === 'browse' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
          }}
        >
          Browse Courses
        </button>
        <button
          onClick={() => setActiveTab('downloads')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'downloads' ? '#8B0000' : 'transparent',
            color: activeTab === 'downloads' ? 'white' : '#333',
            cursor: 'pointer',
            fontWeight: activeTab === 'downloads' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
          }}
        >
          My Downloads
        </button>
        <button
          onClick={() => setActiveTab('settings')}
          style={{
            padding: '15px 25px',
            border: 'none',
            backgroundColor: activeTab === 'settings' ? '#8B0000' : 'transparent',
            color: activeTab === 'settings' ? 'white' : '#333',
            cursor: 'pointer',
            fontWeight: activeTab === 'settings' ? 'bold' : 'normal',
            borderRadius: '4px 4px 0 0',
          }}
        >
          Settings
        </button>
      </nav>

      <main style={{ backgroundColor: 'white', minHeight: 'calc(100vh - 150px)' }}>
        {activeTab === 'browse' && <CourseBrowser />}
        {activeTab === 'downloads' && <DownloadManager />}
        {activeTab === 'settings' && <Settings />}
      </main>
    </div>
  );
}

export default App;
