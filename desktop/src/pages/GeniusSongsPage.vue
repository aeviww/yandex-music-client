<template>
  <q-page class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden">
    <q-scroll-area class="flex-auto min-h-0">
      <div class="pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-[46px]">
        <div v-if="!genius.ready" class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]">
          Включи Genius и добавь токен в настройках, чтобы открывать страницы
          людей.
        </div>

        <div v-else-if="loading" class="flex items-center justify-center h-[300px]">
          <q-spinner size="26px" color="primary" />
        </div>

        <template v-else-if="person">
          <nav class="flex items-center gap-5 mb-5 text-sm">
            <router-link :to="'/genius/' + person.id" exact-active-class="text-[color:var(--accent)]">Обзор</router-link>
            <router-link :to="'/genius/' + person.id + '/songs'" exact-active-class="text-[color:var(--accent)]">Все песни ({{ person.songs.length }})</router-link>
          </nav>
          <div class="flex items-center flex-nowrap bg-gradient-to-br from-[var(--surface-2)] to-[var(--surface)] rounded-[var(--radius-card)] p-[var(--space)] gap-[calc(var(--space)+12px)] min-w-0 overflow-hidden max-h-[520px] [transition:max-height_0.34s_ease,opacity_0.24s_ease,transform_0.34s_ease,margin_0.34s_ease] max-[1360px]:gap-[20px] max-[1024px]:gap-4">
            <div class="!rounded-full size-[min(calc(var(--card-size)+28px),17vw,27vh)] rounded-[var(--radius-item)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
              <img
                v-if="person.image"
                loading="lazy"
                decoding="async"
                :src="person.image"
              />
              <Icon v-else name="ph:users-three" :size="56" class="text-[color:var(--fg-faint)]" />
            </div>

            <div class="flex-1 min-w-0 pb-[4px] max-[1024px]:w-full max-[1024px]:pb-0">
              <div class="text-[12px] text-[color:var(--fg-dim)]">{{ roleLabel }} · все треки</div>
              <div class="text-[length:var(--release-title)] leading-[1.05] font-semibold tracking-[-0.045em] mt-[6px] mx-0 mb-[10px] break-words max-[1024px]:mt-[4px] max-[1024px]:mx-0 max-[1024px]:mb-[8px]">
                {{ person.name
                }}<span
                  v-if="person.verified"
                  class="inline-flex items-center ml-[7px] text-[color:#ffd400] align-middle"
                  title="Подтверждённый аккаунт"
                >
                  <Icon name="ph:check" :size="15" />
                </span>
              </div>

              <div class="flex items-baseline flex-wrap gap-y-0 gap-x-[6px] text-[13px] text-[color:var(--fg-dim)] min-w-0 [&>span]:whitespace-nowrap max-[760px]:text-[12px]">
                <span>
                  {{ plural(person.songs.length, "трек", "трека", "треков") }}
                </span>
                <span v-if="person.followers" class="text-[color:var(--fg-faint)]">
                  · {{ person.followers.toLocaleString("ru-RU") }}
                  {{
                    pluralWord(
                      person.followers,
                      "подписчик",
                      "подписчика",
                      "подписчиков",
                    )
                  }}
                </span>
                <span v-if="person.iq" class="text-[color:var(--fg-faint)]">
                  · {{ person.iq.toLocaleString("ru-RU") }} IQ
                </span>
              </div>

              <div class="flex items-center gap-[8px] flex-wrap mt-[22px] select-none max-[1180px]:gap-[7px] max-[1180px]:mt-[16px] max-[1024px]:mt-[14px]">
                <button
                  class="inline-flex h-8 items-center justify-center px-4 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none max-[760px]:px-[12px]"
                  type="button"
                  @click="open(person.url)"
                >
                  <Icon name="ph:globe" :size="15" />
                  <span class="max-[760px]:hidden">Открыть на Genius</span>
                </button>

                <button class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none max-[760px]:px-[12px]" type="button" @click="load(true)">
                  <Icon name="ph:repeat" :size="15" />
                  <span class="max-[760px]:hidden">Обновить</span>
                </button>

                <button class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none max-[760px]:px-[12px]" type="button" @click="goBack">
                  <Icon name="ph:caret-left" :size="15" />
                  <span class="max-[760px]:hidden">Назад</span>
                </button>
              </div>

              <div class="flex flex-wrap mt-[10px] gap-[6px] max-[900px]:mt-[8px]">
                <button
                  v-if="person.socials.length"
                  class="h-[30px] px-[14px] py-0 inline-flex items-center gap-[6px] rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] text-[color:var(--fg)] text-[12px] font-medium normal-case cursor-pointer select-none transition-[background,border-color] duration-[140ms] ease-[ease] hover:bg-[var(--hover)] hover:border-[color:var(--fg-dim)] hover:text-[color:var(--fg)]"
                  type="button"
                >
                  <span>Ссылки и соцсети</span>
                  <span class="px-[5px] py-0 rounded-[var(--radius-control)] bg-[var(--surface-2)] text-[color:var(--fg-dim)] text-[10px] font-semibold">{{ person.socials.length }}</span>
                  <Icon name="ph:caret-down" :size="12" />

                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" class="select-none overflow-x-hidden max-w-[268px] !rounded-[var(--radius)] border border-solid border-[color:var(--line)] bg-[var(--surface-2)] shadow-[var(--elev-1)]" anchor="bottom left" self="top left">
                    <div class="p-[4px] min-w-[236px] max-w-[260px] overflow-x-hidden overflow-y-auto max-h-[340px] select-none">
                      <div class="pt-[8px] px-[12px] pb-[4px] text-[10px] font-semibold tracking-[0.05em] uppercase text-[color:var(--fg-dim)]">Соцсети</div>
                      <div
                        v-for="social in person.socials"
                        :key="social.url"
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        :title="social.url"
                        v-close-popup
                        @click="open(social.url)"
                      >
                        <Icon :name="iconFor(social.kind)" :size="16" />
                        <span class="min-w-0 flex-1 truncate">{{
                          social.handle || social.kind
                        }}</span>
                      </div>
                    </div>
                  </q-menu>
                </button>

                <button
                  v-if="person.alternate_names.length"
                  class="h-[30px] px-[14px] py-0 inline-flex items-center gap-[6px] rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] text-[color:var(--fg)] text-[12px] font-medium normal-case cursor-pointer select-none transition-[background,border-color] duration-[140ms] ease-[ease] hover:bg-[var(--hover)] hover:border-[color:var(--fg-dim)] hover:text-[color:var(--fg)]"
                  type="button"
                >
                  <span>Также известен как</span>
                  <span class="px-[5px] py-0 rounded-[var(--radius-control)] bg-[var(--surface-2)] text-[color:var(--fg-dim)] text-[10px] font-semibold">{{
                    person.alternate_names.length
                  }}</span>
                  <Icon name="ph:caret-down" :size="12" />

                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" class="select-none overflow-x-hidden max-w-[268px] !rounded-[var(--radius)] border border-solid border-[color:var(--line)] bg-[var(--surface-2)] shadow-[var(--elev-1)]" anchor="bottom left" self="top left">
                    <div class="p-[4px] min-w-[236px] max-w-[260px] overflow-x-hidden overflow-y-auto max-h-[340px] select-none">
                      <div class="pt-[8px] px-[12px] pb-[4px] text-[10px] font-semibold tracking-[0.05em] uppercase text-[color:var(--fg-dim)]">Также известен как</div>
                      <div
                        v-for="name in person.alternate_names"
                        :key="name"
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                      >
                        <span class="min-w-0 flex-1 truncate">{{ name }}</span>
                      </div>
                    </div>
                  </q-menu>
                </button>
              </div>
            </div>
          </div>

          <p v-if="person.description" class="max-w-[760px] mt-[22px] mx-0 mb-0 overflow-hidden text-[color:var(--fg-dim)] text-[13px] leading-[1.55] [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:4] max-[1180px]:max-w-full">
            {{ person.description }}
          </p>

          <div class="flex items-end justify-between mt-[34px] mx-0 mb-[12px] gap-[12px]">
            <div class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em]">Все треки</div>
            <div class="flex items-center gap-[10px]">
              <input
                v-model="query"
                class="w-[210px] px-[11px] py-[6px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[var(--surface)] text-[color:var(--fg)] text-[12.5px] outline-none transition-[border-color] duration-[140ms] ease-[ease] focus:border-[color:var(--fg-dim)] placeholder:text-[color:var(--fg-faint)]"
                type="text"
                placeholder="Найти трек"
              />
              <button
                class="h-[30px] px-[14px] py-0 inline-flex items-center gap-[6px] rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] text-[color:var(--fg)] text-[12px] font-medium normal-case cursor-pointer select-none transition-[background,border-color] duration-[140ms] ease-[ease] hover:bg-[var(--hover)] hover:border-[color:var(--fg-dim)] hover:text-[color:var(--fg)]"
                type="button"
                @click="byTitle = !byTitle"
              >
                <Icon name="ph:funnel-simple" :size="13" />
                <span>{{ byTitle ? "По названию" : "По популярности" }}</span>
              </button>
            </div>
          </div>

          <p v-if="!person.songs.length" class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]">
            В Genius нет списка треков.
          </p>

          <p v-else-if="!shown.length" class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]">
            Ничего не нашлось по запросу «{{ query }}».
          </p>

          <div v-else class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)]">
            <div v-for="song in shown" :key="song.id" class="flex-none">
              <div
                class="relative rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] ease-[ease] hover:bg-[var(--surface)] group/card w-[168px]"
                @click="open(song.url)"
              >
                <div class="!rounded-[var(--art-radius)] relative w-full aspect-square rounded-[var(--radius-item)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
                  <img
                    v-if="song.art"
                    loading="lazy"
                    decoding="async"
                    :src="song.art"
                  />
                  <Icon v-else name="ph:music-note" :size="26" class="text-[color:var(--fg-faint)]" />

                  <button
                    class="absolute right-[8px] bottom-[8px] flex w-[34px] h-[34px] items-center justify-center p-0 border-0 rounded-[calc(var(--radius)*1.5)] bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer select-none opacity-[0] translate-y-[6px] transition-[opacity,transform] duration-[140ms] ease-[ease] group-hover/card:opacity-[1] group-hover/card:translate-y-0"
                    type="button"
                    title="Открыть на Genius"
                    @click.stop="open(song.url)"
                  >
                    <Icon name="ph:globe" :size="15" />
                  </button>
                </div>

                <div class="text-[calc(13px*var(--text-scale,1))] font-medium truncate mt-2">
                  {{ song.title }}
                </div>
                <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">{{ song.artist }}</div>

                <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" context-menu touch-position class="select-none overflow-x-hidden max-w-[268px] !rounded-[var(--radius)] border border-solid border-[color:var(--line)] bg-[var(--surface-2)] shadow-[var(--elev-1)]">
                  <div class="p-[4px] max-w-[260px] overflow-x-hidden select-none min-w-[200px]">
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                      v-close-popup
                      @click="open(song.url)"
                    >
                      <Icon name="ph:globe" :size="17" />
                      <span>Открыть разбор на Genius</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                      v-close-popup
                      @click="searchInApp(song)"
                    >
                      <Icon name="ph:magnifying-glass" :size="17" />
                      <span>Найти в Яндекс Музыке</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </div>
          </div>
        </template>

        <div v-else class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]">
          {{ error || "Не удалось загрузить страницу" }}
        </div>
      </div>
    </q-scroll-area>
  </q-page>
</template>

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { api } from "@/api/client";
import type { GeniusArtist, GeniusHit } from "@/api/types";
import { plural, pluralWord } from "@/lib/format";
import { useGeniusStore } from "@/stores/genius";

const route = useRoute();
const router = useRouter();
const genius = useGeniusStore();

const person = ref<GeniusArtist | null>(null);
const loading = ref(false);
const error = ref("");
const query = ref("");
const byTitle = ref(false);

const id = computed(() => Number(route.params.id) || 0);
const roleLabel = computed(() => String(route.query.role || "Страница Genius"));

const SOCIAL_ICONS: Record<string, string> = {
  instagram: "simple-icons:instagram",
  twitter: "simple-icons:x",
  x: "simple-icons:x",
  facebook: "simple-icons:facebook",
  youtube: "simple-icons:youtube",
  soundcloud: "simple-icons:soundcloud",
  spotify: "simple-icons:spotify",
  vk: "simple-icons:vk",
  telegram: "simple-icons:telegram",
  tiktok: "simple-icons:tiktok",
};

function iconFor(kind: string): string {
  return SOCIAL_ICONS[kind.toLowerCase()] ?? "ph:globe";
}

const shown = computed(() => {
  const list = person.value?.songs || [];
  const needle = query.value.trim().toLowerCase();
  const filtered = needle
    ? list.filter((song) =>
        `${song.title} ${song.artist}`.toLowerCase().includes(needle),
      )
    : list;

  if (!byTitle.value) return filtered;
  return [...filtered].sort((a, b) => a.title.localeCompare(b.title, "ru"));
});

async function load(force = false) {
  if (!genius.ready || !id.value) return;
  loading.value = true;
  error.value = "";
  try {
    person.value = await api.geniusArtist(genius.token.trim(), id.value, force);
  } catch (cause) {
    person.value = null;
    error.value = cause instanceof Error ? cause.message : String(cause);
  } finally {
    loading.value = false;
  }
}

function open(url: string) {
  if (url) void api.openExternal(url);
}

function searchInApp(song: GeniusHit) {
  const text = [song.title, song.artist].filter(Boolean).join(" ");
  void router.push({ path: "/search", query: { q: text } });
}

function goBack() {
  if (window.history.length > 1) router.back();
  else void router.push("/");
}

watch(id, () => void load(), { immediate: true });
</script>
