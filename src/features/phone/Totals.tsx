import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ChevronDown } from 'lucide-react'
import type { Currency, Metric } from '@/shared/types'
import NumberValue from '@/shared/ui/NumberValue'
import { cn } from '@/shared/lib/utils'

interface Props {
  metrics: Metric[]
  currency: Currency | null
}

const amount = (metric: Metric, currency: Currency | null, className?: string) => (
  <NumberValue
    value={metric.totalMinor}
    currencyCode={currency?.code}
    minorUnits={currency?.minorUnits ?? 2}
    className={cn(className, metric.totalMinor < 0 && 'text-destructive')}
  />
)

const Totals = ({ metrics, currency }: Props) => {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  const main = metrics.find((m) => m.kind === 'leftToSpend') ?? metrics[0]
  if (!main) return null
  const others = metrics.filter((m) => m !== main)

  return (
    <section className="flex flex-col gap-2">
      <span className="text-sm font-medium uppercase tracking-widest text-muted-foreground">{t(`metrics.${main.kind}`)}</span>
      {amount(main, currency, 'text-4xl font-extrabold')}
      {others.length > 0 && (
        <>
          <button type="button" className="flex items-center gap-1 self-start py-1 text-sm text-muted-foreground" aria-expanded={open} onClick={() => setOpen((v) => !v)}>
            {t(open ? 'phone.fewerTotals' : 'phone.moreTotals')}
            <ChevronDown className={cn('h-4 w-4 transition-transform', open && 'rotate-180')} aria-hidden="true" />
          </button>
          {open && (
            <dl className="flex flex-col divide-y divide-border rounded-lg border border-border">
              {others.map((metric) => (
                <div key={metric.kind} className="flex items-center justify-between px-4 py-3">
                  <dt className="text-sm text-muted-foreground">{t(`metrics.${metric.kind}`)}</dt>
                  <dd className="font-semibold">{amount(metric, currency)}</dd>
                </div>
              ))}
            </dl>
          )}
        </>
      )}
    </section>
  )
}

export default Totals
