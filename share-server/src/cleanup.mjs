const HOUR = 60 * 60 * 1000;

export function scheduleCleanup({ config, storage, log, intervalMs = HOUR }) {
  const days = Number(config.retentionDays) || 0;
  if (days <= 0) return null;

  const maxAgeMs = days * 24 * HOUR;
  let busy = false;

  async function sweep() {
    if (busy) return 0;
    busy = true;
    try {
      const removed = await storage.sweep(maxAgeMs);
      if (removed > 0) {
        log?.(`removed ${removed} share(s) older than ${days} day(s)`);
      }
      return removed;
    } catch (error) {
      console.error("cleanup failed:", error);
      return 0;
    } finally {
      busy = false;
    }
  }

  void sweep();
  const timer = setInterval(sweep, intervalMs);
  timer.unref?.();

  return {
    sweep,
    stop: () => clearInterval(timer),
  };
}
