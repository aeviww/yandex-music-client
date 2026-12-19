import { defineBoot } from "#q-app/wrappers";
import { initNetwork } from "@/lib/network";
import { watch } from "vue";
import { setCacheAccount } from "@/lib/cache";
import { useLibraryStore } from "@/stores/library";
import { reconnect } from "@/lib/reconnect";
import { useAuthStore } from "@/stores/auth";
import { useGeniusStore } from "@/stores/genius";

export default defineBoot(async ({ router }) => {
  await initNetwork();
  const auth = useAuthStore();
  const library = useLibraryStore();
  const key = "mashiro.lastLibraryUid";
  watch([() => auth.saved, () => auth.profile?.uid], ([saved, profileUid], [wasSaved]) => {
    // Only reuse offline data once the saved login has been confirmed.
    let uid = saved ? profileUid : null;
    if (saved && !uid) {
      try {
        uid = Number(localStorage.getItem(key)) || null;
      } catch {}
    }
    if (saved && wasSaved && profileUid) {
      try {
        const legacy = localStorage.getItem("mashiro.likedAlbums");
        const scoped = "mashiro.likedAlbums." + uid;
        if (legacy && !localStorage.getItem("mashiro.likedAlbums.migrated") && !localStorage.getItem(scoped)) {
          localStorage.setItem(scoped, legacy);
          localStorage.setItem("mashiro.likedAlbums.migrated", String(uid));
          if (library.storageUid === uid) library.bindAccount(null);
        }
      } catch {}
    }
    setCacheAccount(uid ?? null);
    library.bindAccount(uid ?? null);
    try {
      if (uid) localStorage.setItem(key, String(uid));
      else localStorage.removeItem(key);
    } catch {}
  }, { flush: "sync" });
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
