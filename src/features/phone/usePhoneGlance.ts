import { useEffect } from 'react'
import { useMutation, useQuery, useQueryClient, type UseMutationResult } from '@tanstack/react-query'
import { getGlanceState, pickPhoneCopy, refreshPhoneCopy } from '@/shared/api'
import type { GlanceState } from '@/shared/types'

const GLANCE_KEY = ['glance']
export const CHECK_EVERY_MS = 10_000

export const useGlanceState = () => useQuery({ queryKey: GLANCE_KEY, queryFn: getGlanceState })

export const usePhoneFile = () => {
  const queryClient = useQueryClient()
  const onSuccess = (state: GlanceState) => {
    const before = queryClient.getQueryData<GlanceState>(GLANCE_KEY)
    queryClient.setQueryData(GLANCE_KEY, state)
    if (before?.shown?.writtenAt !== state.shown?.writtenAt) {
      void queryClient.invalidateQueries({ predicate: (query) => query.queryKey[0] !== GLANCE_KEY[0] })
    }
  }
  const pick = useMutation({ mutationFn: pickPhoneCopy, onSuccess })
  const refresh = useMutation({ mutationFn: refreshPhoneCopy, onSuccess })
  const autoCheck = useMutation({ mutationFn: refreshPhoneCopy, onSuccess })
  return { pick, refresh, autoCheck }
}

export const useCheckWhileShown = (autoCheck: UseMutationResult<GlanceState, Error, void>) => {
  const { mutate } = autoCheck
  useEffect(() => {
    const checkIfShown = () => {
      if (document.visibilityState === 'visible') mutate()
    }
    checkIfShown()
    const timer = window.setInterval(checkIfShown, CHECK_EVERY_MS)
    document.addEventListener('visibilitychange', checkIfShown)
    return () => {
      window.clearInterval(timer)
      document.removeEventListener('visibilitychange', checkIfShown)
    }
  }, [mutate])
}
