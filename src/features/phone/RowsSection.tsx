import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { Currency, SnapshotRow } from '@/shared/types'
import PhoneRow from './PhoneRow'

interface Props {
  title: string
  rows: SnapshotRow[]
  currency: Currency | null
}

const FIRST_ROWS = 3

const RowsSection = ({ title, rows, currency }: Props) => {
  const { t } = useTranslation()
  const [all, setAll] = useState(false)
  if (rows.length === 0) return null
  const visible = all ? rows : rows.slice(0, FIRST_ROWS)

  return (
    <section className="flex flex-col gap-1">
      <h2 className="text-lg font-semibold">{title}</h2>
      <ul className="flex flex-col divide-y divide-border rounded-lg border border-border bg-card">
        {visible.map((row) => (
          <PhoneRow key={row.accountId} row={row} currency={currency} />
        ))}
      </ul>
      {rows.length > FIRST_ROWS && (
        <button type="button" className="self-start py-2 text-sm font-medium text-primary" onClick={() => setAll((v) => !v)}>
          {all ? t('phone.showFewer') : t('phone.showAll', { count: rows.length })}
        </button>
      )}
    </section>
  )
}

export default RowsSection
