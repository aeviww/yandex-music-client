import { defineBoot } from "#q-app/wrappers";
import { initNetwork } from "@/lib/network";
import { reconnect } from "@/lib/reconnect";
import { useAuthStore } from "@/stores/auth";
import { useGeniusStore } from "@/stores/genius";

export default defineBoot(async ({ router }) => {
  await initNetwork();
  const auth = useAuthStore();
  const genius = useGeniusStore();
  void genius.restoreToken();

  const stop = reconnect(auth, window);
  if (import.meta.hot) import.meta.hot.dispose(stop);

  // Let cached pages and local files open while the network is starting up.
  await Promise.race([auth.restore(), new Promise(resolve => setTimeout(resolve, 1500))]);
  let wasSaved = auth.saved;
  auth.$subscribe(() => {
    if (auth.saved === wasSaved) return;
    wasSaved = auth.saved;
    if (!auth.saved) void router.replace("/login");
    else if (router.currentRoute.value.path === "/login") void router.replace("/");
  }, { detached: true });
});
