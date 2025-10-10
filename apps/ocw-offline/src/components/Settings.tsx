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
    <div style={{ padding: '20px', color: 'var(--text-primary)' }}>
      <h2 style={{ color: 'var(--text-primary)' }}>Settings</h2>

      <div style={{
        marginBottom: '20px',
        padding: '15px',
        backgroundColor: 'var(--bg-tertiary)',
        borderRadius: '8px',
        border: '1px solid var(--border-color)',
      }}>
        <h3 style={{ color: 'var(--text-primary)' }}>Storage Location</h3>
        <p style={{ color: 'var(--text-secondary)' }}>{storagePath || 'Not set'}</p>
      </div>

      <div style={{
        marginBottom: '20px',
        padding: '15px',
        backgroundColor: 'var(--bg-tertiary)',
        borderRadius: '8px',
        border: '1px solid var(--border-color)',
      }}>
        <h3 style={{ color: 'var(--text-primary)' }}>Database</h3>
        <button onClick={initializeApp}>Initialize Database</button>
        {initMessage && (
          <p style={{
            marginTop: '10px',
            color: initMessage.includes('Error') ? '#f44336' : '#4caf50',
          }}>
            {initMessage}
          </p>
        )}
      </div>

      <div style={{
        padding: '15px',
        backgroundColor: 'var(--bg-tertiary)',
        borderRadius: '8px',
        border: '1px solid var(--border-color)',
      }}>
        <h3 style={{ color: 'var(--text-primary)' }}>About</h3>
        <p style={{ color: 'var(--text-secondary)' }}>
          MIT OCW Offline - Desktop application for offline access to MIT OpenCourseWare
        </p>
        <p style={{ color: 'var(--text-secondary)' }}>Built with Tauri + React</p>
      </div>
    </div>
  );
}
