import React from 'react'
import ReactDOM from 'react-dom/client'
import i18n from './i18n'
import './index.css'
import { QueryClientProvider } from '@tanstack/react-query'
import { Toaster } from 'sonner'
import { queryClient } from './app/queryClient'
import { SelectedPersonProvider } from './app/SelectedPersonContext'
import { TimeMachineProvider } from './app/TimeMachineContext'
import PhoneApp from './features/phone/PhoneApp'

if (navigator.language.toLowerCase().startsWith('sk')) {
  void i18n.changeLanguage('sk')
}

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <SelectedPersonProvider>
        <TimeMachineProvider>
          <PhoneApp />
        </TimeMachineProvider>
        <Toaster theme={document.documentElement.classList.contains('dark') ? 'dark' : 'light'} richColors position="top-center" />
      </SelectedPersonProvider>
    </QueryClientProvider>
  </React.StrictMode>,
)
