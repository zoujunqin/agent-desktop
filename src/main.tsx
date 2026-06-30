import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'

const rootEl = document.getElementById('root')
if (!rootEl) {
  throw new Error('Root element #root not found')
}

createRoot(rootEl).render(
  <StrictMode>
    <h1>Agent Desktop</h1>
    <p>Stage A scaffolding. See console for details.</p>
  </StrictMode>,
)
