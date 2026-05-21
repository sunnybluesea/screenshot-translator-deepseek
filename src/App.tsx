import { Component, type ReactNode } from 'react';
import './App.css';
import Popup from './components/Popup';
import Settings from './components/Settings';
import RegionSelector from './components/RegionSelector';
import Translate from './components/Translate';

class ErrorBoundary extends Component<{ children: ReactNode }, { hasError: boolean; error: string }> {
  constructor(props: { children: ReactNode }) {
    super(props);
    this.state = { hasError: false, error: '' };
  }
  static getDerivedStateFromError(error: Error) {
    return { hasError: true, error: error.message };
  }
  componentDidCatch(error: Error) {
    console.error('[ErrorBoundary]', error.message);
  }
  render() {
    if (this.state.hasError) {
      return (
        <div style={{
          display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center',
          height: '100vh', background: '#1e1e2e', color: '#cdd6f4', fontFamily: 'monospace',
          padding: 20, gap: 12
        }}>
          <div style={{ fontSize: 18, color: '#f38ba8' }}>Application Error</div>
          <div style={{ fontSize: 13, opacity: 0.7, textAlign: 'center', maxWidth: 400 }}>
            {this.state.error}
          </div>
          <button
            onClick={() => { this.setState({ hasError: false }); window.location.reload(); }}
            style={{
              marginTop: 8, padding: '8px 24px', background: '#313244',
              border: '1px solid #45475a', borderRadius: 6, color: '#cdd6f4',
              cursor: 'pointer', fontSize: 13
            }}
          >
            Reload
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}

function App() {
  const searchParams = new URLSearchParams(window.location.search);
  const view = searchParams.get('view') || 'popup';

  if (view === 'region-selector') return <ErrorBoundary><RegionSelector /></ErrorBoundary>;
  if (view === 'settings') return <ErrorBoundary><Settings /></ErrorBoundary>;
  if (view === 'translate') return <ErrorBoundary><Translate /></ErrorBoundary>;

  return <ErrorBoundary><Popup /></ErrorBoundary>;
}

export default App;
