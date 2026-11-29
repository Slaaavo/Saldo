import { describe, it, expect, vi, beforeEach, afterEach, type Mock } from 'vitest'
import { act, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { SelectedPersonProvider } from '@/app/SelectedPersonContext'
import type { GlanceState } from '@/shared/types'
import { makeMetric, makeRow, makeSnapshot } from '@/shared/testing/snapshotFixtures'
import PhoneApp from './PhoneApp'
import { CHECK_EVERY_MS } from './usePhoneGlance'

vi.mock('react-i18next', () => ({
  useTranslation: () => ({
    t: (key: string, opts?: Record<string, unknown>) => (opts && 'count' in opts ? `${key}:${String(opts.count)}` : key),
    i18n: { language: 'en' },
  }),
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
        <PhoneApp />
      </SelectedPersonProvider>
    </QueryClientProvider>,
  )
}

const accounts = [1, 2, 3, 4].map((id) => makeRow({ accountId: id, accountName: `Account ${id}`, balanceMinor: id * 1000 }))

describe('PhoneApp', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    ;(getGlanceState as Mock).mockResolvedValue(SHOWN)
    ;(refreshPhoneCopy as Mock).mockResolvedValue(SHOWN)
    ;(getConsolidationCurrency as Mock).mockResolvedValue({ id: 1, code: 'EUR', name: 'Euro', minorUnits: 2, isCustom: false })
    ;(listPersons as Mock).mockResolvedValue([])
    ;(getAccountsSnapshot as Mock).mockResolvedValue(
      makeSnapshot({
        rows: accounts,
        metrics: [makeMetric('totalBalance', { totalMinor: 1000000 }), makeMetric('leftToSpend', { totalMinor: 425000 })],
      }),
    )
  })

  afterEach(() => {
    vi.useRealTimers()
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
    await userEvent.click(screen.getByRole('button', { name: 'phone.showAll:4' }))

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
})
