import { useTranslation } from 'react-i18next'
import { useRouterState } from '@tanstack/react-router'
import { Label } from '../ui/label'
import PersonSelector from '../../features/dashboard/PersonSelector'
import TimeMachinePicker from '../../features/dashboard/TimeMachinePicker'

interface Props {
  pageTitle: string
}

const Header = ({ pageTitle }: Props) => {
  const { t } = useTranslation()
  const routerState = useRouterState()
  const pathname = routerState.location.pathname
  const showDatePicker = pathname === '/dashboard'
  const showPersonSelector = pathname === '/dashboard' || pathname === '/ledger'

  return (
    <header className="sticky top-0 z-20 flex items-center justify-between border-b bg-card px-4 md:px-10 py-3 min-h-16">
      <div className="flex items-center">
        <h1 className="text-xl font-bold tracking-tight">{pageTitle}</h1>
      </div>
      <div className="flex items-center gap-3">
        {showPersonSelector && <PersonSelector />}
        {showDatePicker && (
          <>
            <Label htmlFor="date-picker" className="text-sm font-medium text-muted-foreground">
              {t('header.date')}
            </Label>
            <TimeMachinePicker id="date-picker" className="w-48" />
          </>
        )}
      </div>
    </header>
  )
}

export default Header
