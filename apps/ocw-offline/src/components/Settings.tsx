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
    <div className="settings-container">
      <h2 className="settings-title">Settings</h2>

      <div className="settings-section">
        <h3 className="settings-section-title">Storage Location</h3>
        <p className="settings-section-text">{storagePath || 'Not set'}</p>
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">Database</h3>
        <button className="action-buttons-row" onClick={initializeApp}>Initialize Database</button>
        {initMessage && (
          <p className={`settings-message ${
            initMessage.includes('Error') ? 'settings-message-error' : 'settings-message-success'
          }`}>
            {initMessage}
          </p>
        )}
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">About</h3>
        <p className="settings-section-text">
          MIT OCW Offline - Desktop application for offline access to MIT OpenCourseWare
        </p>
        <p className="settings-section-text">Built with Tauri + React</p>
      </div>
    </div>
  );
}
