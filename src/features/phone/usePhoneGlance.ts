import { useEffect } from 'react'
import { useMutation, useQuery, useQueryClient, type UseMutationResult } from '@tanstack/react-query'
import { getGlanceState, pickPhoneCopy, refreshPhoneCopy } from '@/shared/api'
import type { GlanceState } from '@/shared/types'

const GLANCE_KEY = ['glance']

export const useGlanceState = () => useQuery({ queryKey: GLANCE_KEY, queryFn: getGlanceState })

export const usePhoneFile = () => {
  const queryClient = useQueryClient()
  const onSuccess = (state: GlanceState) => {
    queryClient.setQueryData(GLANCE_KEY, state)
    void queryClient.invalidateQueries({ predicate: (query) => query.queryKey[0] !== GLANCE_KEY[0] })
  }
  const pick = useMutation({ mutationFn: pickPhoneCopy, onSuccess })
  const refresh = useMutation({ mutationFn: refreshPhoneCopy, onSuccess })
  return { pick, refresh }
}

/** MEGA may have synced a newer copy while the app was away. */
export const useRefreshWhenShown = (refresh: UseMutationResult<GlanceState, Error, void>) => {
  const { mutate } = refresh
  useEffect(() => {
    mutate()
    const onVisibility = () => {
      if (document.visibilityState === 'visible') mutate()
    }
    document.addEventListener('visibilitychange', onVisibility)
    return () => document.removeEventListener('visibilitychange', onVisibility)
  }, [mutate])
}
