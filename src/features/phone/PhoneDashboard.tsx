import { useTranslation } from 'react-i18next'
import { RefreshCw } from 'lucide-react'
import type { GlanceProblem } from '@/shared/types'
import { Button } from '@/shared/ui/button'
import { cn } from '@/shared/lib/utils'
import { useSnapshotQuery } from '@/shared/hooks/useSnapshotQuery'
import { useConsolidationCurrencyQuery } from '@/shared/hooks/useConsolidationCurrencyQuery'
import { EMPTY_SNAPSHOT, LIVE, groupRowsByKind } from '@/shared/utils/snapshot'
import { formatDisplayDate } from '@/shared/utils/format'
import PersonSelector from '../dashboard/PersonSelector'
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
  const snapshotQuery = useSnapshotQuery(LIVE)
  const currency = useConsolidationCurrencyQuery().data ?? null
  const { rows, metrics } = snapshotQuery.data ?? EMPTY_SNAPSHOT
  const { accounts, buckets, assets } = groupRowsByKind(rows)

  return (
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
      </header>
      {problem && <ProblemNote problem={problem} onOpen={onOpen} />}
      <Totals metrics={metrics} currency={currency} />
      <RowsSection title={t('accounts.sectionTitle')} rows={accounts} currency={currency} />
      <RowsSection title={t('buckets.sectionTitle')} rows={buckets} currency={currency} />
      <RowsSection title={t('assets.sectionTitle')} rows={assets} currency={currency} />
      <Button variant="ghost" size="sm" className="self-center text-muted-foreground" onClick={onOpen}>
        {t('phone.openOther')}
      </Button>
    </main>
  )
}

export default PhoneDashboard
