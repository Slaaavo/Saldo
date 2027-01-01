import { useTranslation } from 'react-i18next'
import { RefreshCw } from 'lucide-react'
import type { GlanceProblem } from '@/shared/types'
import { Button } from '@/shared/ui/button'
import { Label } from '@/shared/ui/label'
import { cn } from '@/shared/lib/utils'
import { useTimeMachine } from '@/app/useTimeMachine'
import { useSnapshotQuery } from '@/shared/hooks/useSnapshotQuery'
import { useConsolidationCurrencyQuery } from '@/shared/hooks/useConsolidationCurrencyQuery'
import { EMPTY_SNAPSHOT, groupRowsByKind } from '@/shared/utils/snapshot'
import { formatDisplayDate } from '@/shared/utils/format'
import PersonSelector from '../dashboard/PersonSelector'
import TimeMachineBanner from '../dashboard/TimeMachineBanner'
import TimeMachinePicker from '../dashboard/TimeMachinePicker'
import ProblemNote from './ProblemNote'
import Totals from './Totals'
import RowsSection from './RowsSection'

interface Props {
  writtenAt: string | null
  problem: GlanceProblem | null
  refreshing: boolean
  onRefresh: () => void
  onOpen: () => void
}

const PhoneDashboard = ({ writtenAt, problem, refreshing, onRefresh, onOpen }: Props) => {
  const { t, i18n } = useTranslation()
  const { asOf, backToLive } = useTimeMachine()
  const { data: snapshot = EMPTY_SNAPSHOT, isPlaceholderData: showsPreviousPick } = useSnapshotQuery(asOf)
  const currency = useConsolidationCurrencyQuery().data ?? null
  const { rows, metrics } = snapshot
  const { accounts, buckets, assets } = groupRowsByKind(rows)

  return (
    <>
      {asOf.kind === 'at' && (
        <div className="sticky top-0 z-10 -mt-(--inset-top) mb-4 bg-background pt-(--inset-top)">
          <TimeMachineBanner until={asOf.until} onBackToLive={backToLive} />
        </div>
      )}
      <main className="flex flex-col gap-6 px-4">
        <header className="flex flex-col gap-1">
          <div className="flex items-center justify-between gap-3">
            <span className="text-xl font-bold">Saldo</span>
            <PersonSelector />
          </div>
          <div className="flex items-center gap-1 text-xs text-muted-foreground">
            {writtenAt && <span>{t('phone.dataFrom', { date: formatDisplayDate(writtenAt.substring(0, 10), i18n.language), time: writtenAt.substring(11, 16) })}</span>}
            <Button variant="ghost" size="icon" className="h-8 w-8" onClick={onRefresh} disabled={refreshing} aria-label={t('phone.refresh')}>
              <RefreshCw className={cn('h-4 w-4', refreshing && 'animate-spin')} aria-hidden="true" />
            </Button>
          </div>
          <Label htmlFor="date-picker" className="sr-only">
            {t('header.date')}
          </Label>
          <TimeMachinePicker id="date-picker" className="w-full" />
        </header>
        {problem && <ProblemNote problem={problem} onOpen={onOpen} />}
        <div className="flex flex-col gap-6" style={{ visibility: showsPreviousPick ? 'hidden' : 'visible' }}>
          <Totals metrics={metrics} currency={currency} />
          <RowsSection title={t('accounts.sectionTitle')} rows={accounts} currency={currency} />
          <RowsSection title={t('buckets.sectionTitle')} rows={buckets} currency={currency} />
          <RowsSection title={t('assets.sectionTitle')} rows={assets} currency={currency} />
        </div>
        <Button variant="ghost" size="sm" className="self-center text-muted-foreground" onClick={onOpen}>
          {t('phone.openOther')}
        </Button>
      </main>
    </>
  )
}

export default PhoneDashboard
