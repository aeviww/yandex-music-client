import { defineStore } from "pinia";
import { api } from "@/api/client";
import type { Profile } from "@/api/types";

const legacyKey = "mashiro.token";
const rejected = "AUTH_REJECTED";

function describe(error: unknown) {
  return error instanceof Error ? error.message : "Ошибка входа";
}

export const useAuthStore = defineStore("auth", {
  state: () => ({
    saved: false,
    profile: null as Profile | null,
    loading: false,
    error: null as string | null,
    storageFailed: false,
    attempt: 0,
  }),

  getters: {
    isAuthenticated: (s) => s.saved,
    reconnecting: (s) => s.saved && !s.profile,
  },

  actions: {
    async restore() {
      if (this.loading) return;
      this.loading = true;
      const attempt = ++this.attempt;
      try {
        const legacy = localStorage.getItem(legacyKey) ||
          (import.meta.env.DEV ? import.meta.env.VITE_YM_TOKEN?.trim() : null);
        const saved = await api.restore(legacy || null);
        if (attempt !== this.attempt) return;
        this.saved = saved;
        this.storageFailed = false;
        this.error = null;
        if (saved) localStorage.removeItem(legacyKey);
      } catch (e) {
        this.storageFailed = true;
        this.error = describe(e);
      } finally {
        if (attempt === this.attempt) this.loading = false;
      }
      if (this.saved) await this.fetchProfile();
    },

    async login(token: string): Promise<boolean> {
      if (this.loading || !token.trim()) return false;
      this.loading = true;
      this.error = null;
      const attempt = ++this.attempt;
      try {
        const profile = await api.login(token.trim());
        if (attempt !== this.attempt) return false;
        this.profile = profile;
        this.saved = true;
        this.storageFailed = false;
        localStorage.removeItem(legacyKey);
        return true;
      } catch (e) {
        this.error = describe(e) === rejected ? "Яндекс не принял токен" : describe(e);
        return false;
      } finally {
        if (attempt === this.attempt) this.loading = false;
      }
    },

    async fetchProfile() {
      if (!this.saved || this.loading) return;
      this.loading = true;
      const attempt = ++this.attempt;
      try {
        const profile = await api.me();
        if (attempt !== this.attempt) return;
        this.profile = profile;
        this.error = null;
      } catch (e) {
        if (attempt !== this.attempt) return;
        if (describe(e) === rejected) {
          this.saved = false;
          this.profile = null;
          this.error = "Яндекс не принял сохранённый токен. Войди снова.";
        } else {
          this.error = "Нет связи с Яндекс Музыкой. Вход сохранён.";
        }
      } finally {
        if (attempt === this.attempt) this.loading = false;
      }
    },

    async logout() {
      ++this.attempt;
      this.loading = true;
      try {
        await api.logout();
        localStorage.removeItem(legacyKey);
        this.saved = false;
        this.profile = null;
        this.error = null;
        this.storageFailed = false;
        void api.clearDiscordPresence().catch(() => undefined);
        return true;
      } catch (e) {
        this.error = describe(e);
        return false;
      } finally {
        this.loading = false;
      }
    },
  },
});
