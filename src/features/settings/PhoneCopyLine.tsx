import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { getPhoneCopyStatus } from '../../shared/api'
import type { PhoneCopyStatus } from '../../shared/types'
import { formatDisplayDate } from '../../shared/utils/format'
import { Label } from '../../shared/ui/label'

// The watcher writes the copy a few seconds after a change, so the line refreshes while Settings is open.
const REFRESH_MS = 5000

const PhoneCopyLine = () => {
  const { t, i18n } = useTranslation()
  const { data } = useQuery({ queryKey: ['phone-copy'], queryFn: getPhoneCopyStatus, refetchOnMount: 'always', refetchInterval: REFRESH_MS })
  if (!data) return null

  const statusText = (status: PhoneCopyStatus) => {
    switch (status.state) {
      case 'pending':
        return t('dataStorage.phoneCopy.pending')
      case 'written':
        return t('dataStorage.phoneCopy.written', { date: formatDisplayDate(status.writtenAt.substring(0, 10), i18n.language), time: status.writtenAt.substring(11, 16) })
      case 'failed':
        return t('dataStorage.phoneCopy.failed', { error: status.message })
    }
  }

  return (
    <div className="flex flex-col gap-3 mt-6">
      <Label>{t('dataStorage.phoneCopy.label')}</Label>
      <p className="text-sm text-muted-foreground">{t('dataStorage.phoneCopy.desc')}</p>
      <p className="select-text break-all rounded-md bg-muted px-3 py-2 font-mono text-sm">{data.path}</p>
      <p className={data.state === 'failed' ? 'text-sm text-destructive' : 'text-sm text-muted-foreground'}>{statusText(data)}</p>
    </div>
  )
}

export default PhoneCopyLine
