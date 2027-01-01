import { useTranslation } from 'react-i18next'
import { Button } from '@/shared/ui/button'
import PhoneDashboard from './PhoneDashboard'
import ProblemNote from './ProblemNote'
import { useCheckWhileShown, useGlanceState, usePhoneFile } from './usePhoneGlance'

const PhoneApp = () => {
  const { t } = useTranslation()
  const glance = useGlanceState()
  const { pick, refresh, autoCheck } = usePhoneFile()
  useCheckWhileShown(autoCheck)

  if (!glance.data) return null
  const { shown, problem } = glance.data
  const onOpen = () => pick.mutate()

  return (
    <div className="min-h-dvh bg-background pb-[max(env(safe-area-inset-bottom),1rem)] pt-(--inset-top) text-foreground [--inset-top:max(env(safe-area-inset-top),1.5rem)]">
      {shown ? (
        <PhoneDashboard writtenAt={shown.writtenAt} problem={problem} refreshing={refresh.isPending} onRefresh={() => refresh.mutate()} onOpen={onOpen} />
      ) : (
        <main className="flex min-h-[80dvh] flex-col justify-center gap-4 px-6">
          <h1 className="text-2xl font-bold">{t('phone.noCopy.title')}</h1>
          <p className="text-muted-foreground">{t('phone.noCopy.body')}</p>
          {problem && <ProblemNote problem={problem} />}
          <Button size="lg" onClick={onOpen} disabled={pick.isPending}>
            {t('phone.noCopy.button')}
          </Button>
        </main>
      )}
    </div>
  )
}

export default PhoneApp
