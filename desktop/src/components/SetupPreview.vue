<template>
  <div
    ref="frame"
    class="frame"
    :class="{ strip }"
    aria-label="Пример интерфейса"
  >
    <div class="sample" :style="{ zoom: scale }">
      <div v-if="!strip && s.topbarVisible" class="top">
        <Icon name="mingcute:arrow-left-line" /><Icon
          name="mingcute:arrow-right-line"
        />
        <span v-if="s.topbarShowSearch" class="search"
          ><Icon name="mingcute:search-2-line" :size="17" />Поиск музыки</span
        >
        <span v-if="s.topbarShowAccount" class="account">М</span>
      </div>
      <div v-if="!strip" class="layout">
        <aside>
          <div
            v-for="id in s.sidebarItems"
            :key="id"
            class="nav-item"
            :class="{ current: id === 'home' }"
          >
            <Icon
              :name="s.sidebarIcons[id] || ALL_NAV_ITEMS[id].icon"
              :size="19"
            />
            <span>{{ s.sidebarLabels[id] || ALL_NAV_ITEMS[id].label }}</span>
          </div>
          <div class="collection">
            Плейлисты
            <Icon
              v-if="s.showSidebarEditButton"
              name="mingcute:edit-2-line"
              :size="16"
            />
          </div>
          <div
            v-for="(title, i) in records.slice(0, 3)"
            :key="title"
            class="nav-item"
          >
            <div
              v-if="s.showPlaylistCovers"
              class="art"
              :class="'art' + i"
            ></div>
            <span>{{ title }}</span>
          </div>
        </aside>
        <div class="feed">
          <div class="greeting">
            Добрый вечер<span v-if="s.showHomeEditButton"
              ><Icon name="mingcute:edit-2-line" :size="15" />Настроить</span
            >
          </div>
          <div v-if="s.homeWave || s.homeResume" class="feature">
            <div v-if="s.homeResume" class="resume">
              <div class="art art0"></div>
              <div>
                <b>После дождя</b><small>Полюс</small
                ><span
                  ><Icon name="mingcute:play-fill" :size="15" />Продолжить</span
                >
              </div>
            </div>
            <div v-if="s.homeWave" class="wave">
              <WaveBackdrop :playing="false" />
              <b><Icon name="mingcute:play-fill" :size="23" />Моя волна</b>
            </div>
          </div>
          <div v-for="id in s.homeSections" :key="id" class="shelf">
            <div class="heading">
              {{ s.homeLabels[id] || ALL_HOME_SECTIONS[id].label }}
            </div>
            <div class="covers">
              <div v-for="(name, i) in records" :key="name">
                <div
                  class="art"
                  :class="'art' + ((i + offset(id)) % records.length)"
                ></div>
                <span>{{ records[(i + offset(id)) % records.length] }}</span>
              </div>
            </div>
          </div>
        </div>
      </div>
      <div class="bar">
        <div v-if="s.playerVisualizer" class="spectrum" aria-hidden="true">
          <i
            v-for="i in 108"
            :key="i"
            :style="{
              height:
                10 +
                Math.abs(Math.sin(i * 0.32) * Math.cos(i * 0.07)) * 65 +
                '%',
            }"
          ></i>
        </div>
        <div v-for="zone in zones" :key="zone" :class="zone">
          <div
            v-if="zone === 'left'"
            class="metadata"
            :class="{ reverse: s.artworkRight }"
          >
            <div v-if="s.showPlayerArtwork" class="art art0"></div>
            <div v-if="s.showTrackInfo" class="track">
              <b>После дождя</b><small>Полюс</small>
            </div>
          </div>
          <div class="controls">
            <span
              v-for="id in ui.playerZoneButtons(zone)"
              :key="id"
              :class="{ play: id === 'play' }"
            >
              <Icon :name="icons.get(id)!" :size="s.playerIconSize" />
              <i v-if="id === 'volume'" class="volume"></i>
            </span>
          </div>
          <div v-if="zone === 'center'" class="timeline">
            <span v-if="s.playerShowTimes">1:24</span>
            <i :style="{ height: s.playerProgressThickness + 'px' }"></i>
            <span v-if="s.playerShowTimes">3:42</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
<script setup lang="ts">
import { ref, computed, onMounted, onBeforeUnmount } from "vue";
import {
  useUiStore,
  playerButtonCatalog,
  type HomeSectionId,
} from "@/stores/ui";
import { ALL_NAV_ITEMS, ALL_HOME_SECTIONS } from "@/constants/navigation";
import WaveBackdrop from "./player/WaveBackdrop.vue";
const props = defineProps<{ strip: boolean }>();
const ui = useUiStore();
const s = computed(() => ui.settings);
const frame = ref<HTMLElement>();
const width = ref(0);
const scale = computed(() =>
  Math.min(1, (width.value || 1000) / (props.strip ? 980 : 1040)),
);
const resize = new ResizeObserver(([entry]) => {
  width.value = entry.contentRect.width;
});
onMounted(() => resize.observe(frame.value!));
onBeforeUnmount(() => resize.disconnect());
const records = [
  "После дождя",
  "Вечер у моря",
  "Синяя линия",
  "Тихий час",
  "На повторе",
  "Без слов",
];
const offset = (id: HomeSectionId) =>
  Object.keys(ALL_HOME_SECTIONS).indexOf(id);
const zones = ["left", "center", "right"] as const;
const icons = new Map(playerButtonCatalog.map((b) => [b.id, b.icon]));
</script>
<style scoped>
.frame {
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  border-radius: 16px;
  background: var(--bg);
  border: 1px solid var(--line);
  box-shadow: 0 14px 34px #0002;
}
.sample {
  height: 100%;
  display: flex;
  flex-direction: column;
  font: 15px/1.35 var(--app-font);
  color: var(--fg);
  background: var(--bg);
  transition:
    background 0.25s,
    color 0.25s;
}
.top,
.search,
.nav-item,
.collection,
.greeting,
.greeting span,
.feature,
.resume,
.resume span,
.wave,
.wave b,
.bar,
.metadata,
.controls,
.controls span,
.timeline,
.left,
.right,
.covers {
  display: flex;
  align-items: center;
}
.top {
  height: var(--topbar-height);
  flex: none;
  gap: 20px;
  padding: 0 20px;
  border-bottom: 1px solid var(--line);
  background: var(--topbar-bg);
}
.search {
  margin: auto;
  width: 44%;
  background: var(--surface);
  height: 32px;
  border-radius: var(--radius-control);
  padding: 0 12px;
  color: var(--fg-dim);
  gap: 10px;
}
.account {
  border-radius: 50%;
  background: var(--accent);
  color: var(--on-accent);
  width: 29px;
  line-height: 29px;
  text-align: center;
  font-weight: 700;
}
.layout {
  min-height: 0;
  display: grid;
  grid-template-columns: var(--sidebar-width) 1fr;
  flex: 1;
}
aside,
.feed {
  min-width: 0;
  overflow: auto;
  scrollbar-width: thin;
  overscroll-behavior: contain;
}
aside {
  padding: 18px 12px;
  border-right: 1px solid var(--line);
  background: var(--secondary);
}
.nav-item {
  gap: 12px;
  padding: 10px 13px;
  color: var(--fg-dim);
  border-radius: var(--radius-item);
  font-weight: 550;
}
.nav-item span,
.track b,
.covers span {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  display: block;
}
.current {
  background: var(--surface-2);
  color: var(--fg);
}
.collection {
  justify-content: space-between;
  margin: 16px 13px 4px;
  padding-top: 17px;
  border-top: 1px solid var(--line);
  color: var(--fg-dim);
  font-size: 14px;
}
.feed {
  padding: 24px var(--page-padding, 32px);
}
.greeting,
.heading {
  font-size: 27px;
  font-weight: 700;
  letter-spacing: -0.035em;
  justify-content: space-between;
}
.greeting span {
  font-size: 13px;
  font-weight: 500;
  gap: 6px;
  background: var(--surface);
  padding: 7px 12px;
  border-radius: var(--radius-control);
  letter-spacing: 0;
}
.feature {
  gap: 16px;
  padding: 20px 0;
  border-bottom: 1px solid var(--line);
}
.resume,
.wave {
  flex: 1;
  gap: 16px;
  min-width: 0;
}
.resume b {
  font-size: 21px;
}
small {
  display: block;
  color: var(--fg-dim);
  font-size: 14px;
  margin-top: 3px;
}
.resume span {
  margin-top: 16px;
  border-radius: 30px;
  background: var(--fg);
  color: var(--bg);
  font-weight: 600;
  padding: 8px 14px;
  font-size: 13px;
  gap: 5px;
  width: fit-content;
}
.wave {
  position: relative;
  justify-content: center;
  height: 150px;
  isolation: isolate;
}
.wave b {
  position: relative;
  gap: 9px;
  font-size: 25px;
  letter-spacing: -0.035em;
}
.heading {
  font-size: 22px;
  margin: 20px 0 12px;
}
.covers {
  align-items: start;
  overflow-x: auto;
  scrollbar-width: none;
  gap: var(--space, 16px);
}
.covers > div {
  flex: none;
  width: var(--card-size, 142px);
}
.covers span {
  margin-top: 9px;
  font-weight: 600;
}
.art {
  aspect-ratio: 1;
  border-radius: var(--art-radius);
  flex: none;
  overflow: hidden;
  position: relative;
}
.resume .art {
  width: min(43%, var(--card-size, 142px));
}
.nav-item .art {
  width: 29px;
}
.art0 {
  background:
    radial-gradient(circle at 64% 33%, #fff4c0 0 12%, transparent 12.5%),
    linear-gradient(#984968, #ff9e7a 44%, #ffcd8c 60%, #7d4562);
}
.art0:after,
.art1:after {
  content: "";
  position: absolute;
  inset: 0;
  background: linear-gradient(165deg, #cd7771 40%, #36253f 69%);
  clip-path: polygon(
    0 40%,
    16% 48%,
    34% 43%,
    62% 59%,
    88% 48%,
    100% 54%,
    100% 100%,
    0 100%
  );
}
.art0:before,
.art1:before {
  content: "";
  position: absolute;
  inset: 0;
  z-index: 1;
  background: #241d36;
  clip-path: polygon(0 78%, 50% 66%, 70% 72%, 100% 58%, 100% 100%, 0 100%);
}
.art1 {
  background: linear-gradient(155deg, #93d4ce, #faf4bf);
}
.art1:after {
  background: #287a8a;
  transform: scaleX(-1);
}
.art1:before {
  background: #173f51;
}
.art2 {
  background: repeating-radial-gradient(
    ellipse at 84% 110%,
    #0e2496 0 6%,
    #98c5fe 6.3% 9%
  );
}
.art3 {
  background:
    radial-gradient(ellipse at 80% 60%, #ffdc95, transparent 52%),
    radial-gradient(circle at 38% 80%, #b84554, transparent 50%), #692448;
}
.art4 {
  background: repeating-linear-gradient(40deg, #202023 0 9%, #c4ce92 9.5% 15%);
}
.art5 {
  background: radial-gradient(
    circle at 45% 55%,
    #f6bf6b 0 25%,
    #c7614a 25.5% 43%,
    #5a2237 43.5%
  );
}
.bar {
  position: relative;
  flex: none;
  min-height: var(--player-height);
  padding: 0 var(--player-pad);
  display: grid;
  grid-template-columns: minmax(0, var(--player-meta-width)) minmax(
      300px,
      1fr
    ) auto;
  gap: 14px;
  border-top: 1px solid var(--line);
  background: var(--player-bg);
  overflow: hidden;
}
.left,
.center,
.right {
  min-width: 0;
  position: relative;
  gap: 12px;
}
.right {
  justify-content: flex-end;
}
.metadata {
  gap: 12px;
  min-width: 0;
}
.reverse {
  flex-direction: row-reverse;
}
.track {
  min-width: 0;
}
.metadata .art {
  width: var(--player-cover);
}
.controls {
  gap: var(--player-gap);
  justify-content: center;
}
.controls span {
  justify-content: center;
  gap: 9px;
  padding: 5px;
}
.controls .play {
  background: var(--fg);
  color: var(--bg);
  padding: 9px;
  border-radius: 50%;
}
.timeline {
  width: var(--player-progress-width);
  margin: 6px auto 0;
  gap: 10px;
  color: var(--fg-dim);
  font-size: 12px;
}
.timeline i,
.volume {
  border-radius: 10px;
  background: linear-gradient(90deg, var(--accent) 38%, var(--surface-2) 38%);
  flex: 1;
}
.volume {
  width: 70px;
  height: 4px;
}
.spectrum {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: end;
  gap: 3px;
  opacity: calc(var(--spectrum-opacity) * 0.44);
  pointer-events: none;
}
.spectrum i {
  flex: 1;
  background: linear-gradient(transparent, var(--accent));
}
.strip .sample {
  height: auto;
}
</style>
