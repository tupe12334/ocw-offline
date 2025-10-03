import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

export function Settings() {
  const [storagePath, setStoragePath] = useState<string>('');
  const [initMessage, setInitMessage] = useState<string>('');

  useEffect(() => {
    loadSettings();
  }, []);

  const loadSettings = async () => {
    try {
      const path = await invoke<string>('get_storage_path');
      setStoragePath(path);
    } catch (err) {
      console.error('Failed to load settings:', err);
      setStoragePath(`Error: ${String(err)}`);
    }
  };

  const initializeApp = async () => {
    try {
      const result = await invoke<string>('init_app');
      setInitMessage(result);
    } catch (err) {
      setInitMessage(`Error: ${String(err)}`);
    }
  };

  return (
    <div style={{ padding: '20px' }}>
      <h2>Settings</h2>

      <div style={{ marginBottom: '20px' }}>
        <h3>Storage Location</h3>
        <p>{storagePath || 'Not set'}</p>
      </div>

      <div style={{ marginBottom: '20px' }}>
        <button onClick={initializeApp}>Initialize Database</button>
        {initMessage && (
          <p style={{ marginTop: '10px', color: initMessage.includes('Error') ? 'red' : 'green' }}>
            {initMessage}
          </p>
        )}
      </div>

      <div>
        <h3>About</h3>
        <p>MIT OCW Offline - Desktop application for offline access to MIT OpenCourseWare</p>
        <p>Built with Tauri + React</p>
      </div>
    </div>
  );
}
