import { useTranslation } from 'react-i18next'
import type { Currency, SnapshotRow } from '@/shared/types'
import NumberValue from '@/shared/ui/NumberValue'
import { cn } from '@/shared/lib/utils'
import { VerificationLine } from '../dashboard/AccountCard/VerificationLine'

interface Props {
  row: SnapshotRow
  currency: Currency | null
}

const rowAmount = ({ row, currency }: Props) => {
  if (row.bucket) {
    return (
      <NumberValue
        value={row.countedMinor}
        currencyCode={currency?.code ?? row.currencyCode}
        minorUnits={currency?.minorUnits ?? row.currencyMinorUnits}
        className={cn(!row.bucket.enabled ? 'text-muted-foreground' : row.countedMinor < 0 && 'text-destructive')}
      />
    )
  }
  if (row.isCustom && row.valuation.kind !== 'noRate' && currency) {
    const value = row.valuation.valueMinor
    return <NumberValue value={value} currencyCode={currency.code} minorUnits={currency.minorUnits} className={cn(value < 0 && 'text-destructive')} />
  }
  return <NumberValue value={row.balanceMinor} currencyCode={row.currencyCode} minorUnits={row.currencyMinorUnits} className={cn(row.balanceMinor < 0 && 'text-destructive')} />
}

const PhoneRow = ({ row, currency }: Props) => {
  const { t } = useTranslation()
  return (
    <li className="flex items-start justify-between gap-3 px-4 py-3">
      <div className="flex min-w-0 flex-col gap-0.5">
        <span className="truncate font-medium">{row.accountName}</span>
        <VerificationLine row={row} />
        {row.bucket && !row.bucket.enabled && <span className="text-xs text-muted-foreground">{t('buckets.off')}</span>}
      </div>
      <span className="shrink-0 text-right font-semibold">{rowAmount({ row, currency })}</span>
    </li>
  )
}

export default PhoneRow
