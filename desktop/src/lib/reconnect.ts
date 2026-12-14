import type { useAuthStore } from "@/stores/auth";

export function reconnect(auth: ReturnType<typeof useAuthStore>, events: EventTarget, initial = 3000) {
  let delay = initial;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const retry = () => {
    if (auth.loading) return;
    if (auth.storageFailed) void auth.restore();
    else if (auth.reconnecting) void auth.fetchProfile();
  };

  function schedule() {
    clearTimeout(timer);
    if (!auth.reconnecting && !auth.storageFailed) delay = initial;
    else if (!auth.loading) {
      timer = setTimeout(retry, delay);
      delay = Math.min(60_000, delay * 2);
    }
  }
  const stop = auth.$subscribe(schedule, { detached: true });
  schedule();
  events.addEventListener("online", retry);
  return () => {
    clearTimeout(timer);
    stop();
    events.removeEventListener("online", retry);
  };
}
