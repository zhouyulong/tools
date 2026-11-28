export type TaskPageTab = 'pending' | 'history'

export function taskPageTabFromHash(hash: string): TaskPageTab {
  return hash === '#history' ? 'history' : 'pending'
}

export function isTaskPageHash(hash: string): boolean {
  return hash === '#tasks' || hash === '#history'
}
