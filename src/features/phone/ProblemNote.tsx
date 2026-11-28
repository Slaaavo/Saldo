import { useTranslation } from 'react-i18next'
import type { GlanceProblem } from '@/shared/types'
import { Button } from '@/shared/ui/button'

interface Props {
  problem: GlanceProblem
  onOpen?: () => void
}

const ProblemNote = ({ problem, onOpen }: Props) => {
  const { t } = useTranslation()
  return (
    <div role="status" className="flex flex-col gap-2 rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-800 dark:bg-amber-950/40 dark:text-amber-300">
      <p>{t(`phone.problems.${problem}`)}</p>
      {onOpen && (
        <Button variant="outline" size="sm" className="self-start" onClick={onOpen}>
          {t('phone.openAgain')}
        </Button>
      )}
    </div>
  )
}

export default ProblemNote
