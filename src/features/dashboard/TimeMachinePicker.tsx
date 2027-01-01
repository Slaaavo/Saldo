import { useTranslation } from 'react-i18next'
import { cn } from '@/shared/lib/utils'
import { DatePicker } from '../../shared/ui/date-picker'
import { useTimeMachine } from '../../app/useTimeMachine'

interface Props {
  id?: string
  className?: string
}

const TimeMachinePicker = ({ id, className }: Props) => {
  const { t } = useTranslation()
  const { asOf, travelTo, backToLive } = useTimeMachine()

  return (
    <DatePicker
      id={id}
      value={asOf.kind === 'at' ? asOf.until : undefined}
      onChange={(date) => (date ? travelTo(date) : backToLive())}
      placeholder={t('timeMachine.live')}
      clearable
      showToday={false}
      className={cn(className, asOf.kind === 'at' && 'border-amber-500 text-amber-800 dark:border-amber-500/70 dark:text-amber-300')}
    />
  )
}

export default TimeMachinePicker
