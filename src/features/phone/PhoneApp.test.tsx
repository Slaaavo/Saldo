import { describe, it, expect, vi, beforeEach, afterEach, type Mock } from 'vitest'
import { act, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { SelectedPersonProvider } from '@/app/SelectedPersonContext'
import { TimeMachineProvider } from '@/app/TimeMachineContext'
import type { AsOf, GlanceState, Snapshot } from '@/shared/types'
import { makeMetric, makeRow, makeSnapshot } from '@/shared/testing/snapshotFixtures'
import PhoneApp from './PhoneApp'
import { CHECK_EVERY_MS } from './usePhoneGlance'

vi.mock('react-i18next', async () => ({
  ...(await import('@/shared/testing/i18nMock')).i18nMock,
  Trans: ({ i18nKey }: { i18nKey: string }) => i18nKey,
}))

vi.mock('@/shared/api', () => ({
  getGlanceState: vi.fn(),
  pickPhoneCopy: vi.fn(),
  refreshPhoneCopy: vi.fn(),
  getAccountsSnapshot: vi.fn(),
  getConsolidationCurrency: vi.fn(),
  listPersons: vi.fn(),
}))
import { getAccountsSnapshot, getConsolidationCurrency, getGlanceState, listPersons, pickPhoneCopy, refreshPhoneCopy } from '@/shared/api'

const SHOWN: GlanceState = { shown: { writtenAt: '2026-11-28T14:05:00' }, problem: null }

const renderApp = () => {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: 0 } } })
  render(
    <QueryClientProvider client={queryClient}>
      <SelectedPersonProvider>
        <TimeMachineProvider>
          <PhoneApp />
        </TimeMachineProvider>
      </SelectedPersonProvider>
    </QueryClientProvider>,
  )
}

const accounts = [1, 2, 3, 4].map((id) => makeRow({ accountId: id, accountName: `Account ${id}`, balanceMinor: id * 1000 }))

const LIVE_SNAPSHOT = makeSnapshot({
  rows: accounts,
  metrics: [makeMetric('totalBalance', { totalMinor: 1000000 }), makeMetric('leftToSpend', { totalMinor: 425000 })],
})

const october20 = (accountName: string) =>
  makeSnapshot({ rows: [makeRow({ accountId: 5, accountName, balanceMinor: 7700 })], metrics: [makeMetric('leftToSpend', { totalMinor: 88800 })] })

const answerSnapshots = (picked: Snapshot) =>
  (getAccountsSnapshot as Mock).mockImplementation(async (asOf: AsOf) => {
    if (asOf.kind === 'live') return LIVE_SNAPSHOT
    if (asOf.until === '2026-10-20') return picked
    throw new Error(`No snapshot for ${asOf.until}`)
  })

const NOTE = 'timeMachine.viewing (date=20 October 2026)'
const LIVE_LEFT_TO_SPEND = '4 250.00 EUR'
const OCTOBER_LEFT_TO_SPEND = '888.00 EUR'

const pickOctober20 = async (user: ReturnType<typeof userEvent.setup>) => {
  await user.click(await screen.findByLabelText('header.date'))
  await user.click(await screen.findByRole('button', { name: /October 20th, 2026/ }))
}

describe('PhoneApp', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    ;(getGlanceState as Mock).mockResolvedValue(SHOWN)
    ;(refreshPhoneCopy as Mock).mockResolvedValue(SHOWN)
    ;(getConsolidationCurrency as Mock).mockResolvedValue({ id: 1, code: 'EUR', name: 'Euro', minorUnits: 2, isCustom: false })
    ;(listPersons as Mock).mockResolvedValue([])
    answerSnapshots(october20('Closed account'))
  })

  afterEach(() => {
    vi.useRealTimers()
    vi.restoreAllMocks()
  })

  it('asks for the folder before a copy was picked, and opens the picker', async () => {
    ;(getGlanceState as Mock).mockResolvedValue({ shown: null, problem: null })
    ;(refreshPhoneCopy as Mock).mockResolvedValue({ shown: null, problem: null })
    ;(pickPhoneCopy as Mock).mockResolvedValue(SHOWN)
    renderApp()

    await userEvent.click(await screen.findByRole('button', { name: 'phone.noCopy.button' }))

    expect(pickPhoneCopy).toHaveBeenCalledOnce()
    expect(await screen.findByText('metrics.leftToSpend')).toBeInTheDocument()
  })

  it('reads the copy again when it starts', async () => {
    renderApp()

    await screen.findByText('metrics.leftToSpend')
    expect(refreshPhoneCopy).toHaveBeenCalledOnce()
  })

  it('checks the file every 10 seconds while open and shows a newer copy', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    renderApp()
    expect(await screen.findByText('Account 1')).toBeInTheDocument()
    ;(refreshPhoneCopy as Mock).mockResolvedValue({ ...SHOWN, shown: { writtenAt: '2026-11-29T19:30:00' } })
    ;(getAccountsSnapshot as Mock).mockResolvedValue(makeSnapshot({ rows: [makeRow({ accountId: 9, accountName: 'Account 9' })] }))

    await act(() => vi.advanceTimersByTimeAsync(CHECK_EVERY_MS))

    expect(await screen.findByText('Account 9')).toBeInTheDocument()
  })

  it('computes the numbers again on every check, as on a new day with the same copy', async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true })
    renderApp()
    expect(await screen.findByText('Account 1')).toBeInTheDocument()
    ;(getAccountsSnapshot as Mock).mockResolvedValue(makeSnapshot({ rows: [makeRow({ accountId: 9, accountName: 'Account 9' })] }))

    await act(() => vi.advanceTimersByTimeAsync(CHECK_EVERY_MS))

    expect(refreshPhoneCopy).toHaveBeenCalledTimes(2)
    expect(await screen.findByText('Account 9')).toBeInTheDocument()
  })

  it('shows Left to Spend and folds the other totals until tapped', async () => {
    renderApp()

    expect(await screen.findByText('metrics.leftToSpend')).toBeInTheDocument()
    expect(screen.queryByText('metrics.totalBalance')).not.toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'phone.moreTotals' }))

    expect(screen.getByText('metrics.totalBalance')).toBeInTheDocument()
  })

  it('shows three accounts and the rest on tap', async () => {
    renderApp()

    expect(await screen.findByText('Account 3')).toBeInTheDocument()
    expect(screen.queryByText('Account 4')).not.toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'phone.showAll (count=4)' }))

    expect(screen.getByText('Account 4')).toBeInTheDocument()
  })

  it.each(['notPhoneCopy', 'unreadable', 'noCopyInFolder'] as const)('keeps the last copy on screen and offers to choose the folder again after %s', async (problem) => {
    ;(refreshPhoneCopy as Mock).mockResolvedValue({ ...SHOWN, problem })
    ;(pickPhoneCopy as Mock).mockResolvedValue(SHOWN)
    renderApp()

    expect(await screen.findByText(`phone.problems.${problem}`)).toBeInTheDocument()
    expect(await screen.findByText('Account 1')).toBeInTheDocument()
    await userEvent.click(screen.getByRole('button', { name: 'phone.openAgain' }))

    expect(pickPhoneCopy).toHaveBeenCalledOnce()
  })

  describe('time machine', () => {
    const setup = () => {
      vi.useFakeTimers({ shouldAdvanceTime: true, now: new Date(2026, 9, 25, 10, 0, 0) })
      renderApp()
      return userEvent.setup({ advanceTimers: vi.advanceTimersByTime })
    }

    it('starts live, without the note', async () => {
      setup()

      expect(await screen.findByText('Account 1')).toBeInTheDocument()
      expect(screen.getByLabelText('header.date')).toHaveTextContent('timeMachine.live')
      expect(screen.queryByText(/timeMachine\.viewing/)).not.toBeInTheDocument()
    })

    it('shows the rows and totals of the picked day, and a note with the day', async () => {
      const user = setup()

      await pickOctober20(user)

      expect(await screen.findByText('Closed account')).toBeInTheDocument()
      expect(screen.getByText(OCTOBER_LEFT_TO_SPEND)).toBeInTheDocument()
      expect(screen.queryByText('Account 1')).not.toBeInTheDocument()
      expect(screen.queryByText(LIVE_LEFT_TO_SPEND)).not.toBeInTheDocument()
      expect(screen.getByText(NOTE)).toBeInTheDocument()
      expect(screen.getByLabelText('header.date')).toHaveTextContent('20 October 2026')
    })

    it('hides the live numbers while the picked day loads', async () => {
      const user = setup()
      expect(await screen.findByText('Account 1')).toBeVisible()
      let answer: (snapshot: Snapshot) => void = () => {}
      ;(getAccountsSnapshot as Mock).mockReturnValue(new Promise<Snapshot>((resolve) => (answer = resolve)))

      await pickOctober20(user)

      expect(screen.getByText(NOTE)).toBeVisible()
      expect(screen.getByText('Account 1')).not.toBeVisible()
      expect(screen.getByText(LIVE_LEFT_TO_SPEND)).not.toBeVisible()

      await act(async () => answer(october20('Closed account')))

      expect(await screen.findByText('Closed account')).toBeVisible()
      expect(screen.getByText(OCTOBER_LEFT_TO_SPEND)).toBeVisible()
    })

    it('returns to the live rows and drops the note on Back to live', async () => {
      const user = setup()
      await pickOctober20(user)
      await screen.findByText('Closed account')

      await user.click(screen.getByRole('button', { name: 'timeMachine.backToLive' }))

      expect(await screen.findByText('Account 1')).toBeInTheDocument()
      expect(screen.getByText(LIVE_LEFT_TO_SPEND)).toBeInTheDocument()
      expect(screen.queryByText('Closed account')).not.toBeInTheDocument()
      expect(screen.queryByText(NOTE)).not.toBeInTheDocument()
    })

    it('stays on the picked day after a 10 second check and after the app was hidden, with the numbers of the newest copy', async () => {
      const user = setup()
      await pickOctober20(user)
      await screen.findByText('Closed account')

      answerSnapshots(october20('After the check'))
      await act(() => vi.advanceTimersByTimeAsync(CHECK_EVERY_MS))

      expect(await screen.findByText('After the check')).toBeInTheDocument()
      expect(screen.getByText(NOTE)).toBeInTheDocument()

      const visibility = vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('hidden')
      act(() => void document.dispatchEvent(new Event('visibilitychange')))
      answerSnapshots(october20('After coming back'))
      visibility.mockReturnValue('visible')
      act(() => void document.dispatchEvent(new Event('visibilitychange')))

      expect(await screen.findByText('After coming back')).toBeInTheDocument()
      expect(screen.getByText(NOTE)).toBeInTheDocument()
      expect(screen.queryByText('Account 1')).not.toBeInTheDocument()
    })
  })
})
