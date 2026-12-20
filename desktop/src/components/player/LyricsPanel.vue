<template>
  <div
    ref="root"
    class="fixed flex flex-col overflow-hidden isolate bg-[color-mix(in_srgb,var(--bg)_65%,black)] text-[color:#fff]"
    :class="
      player.lyricsFullscreen
        ? 'inset-0 z-[2700] rounded-none transition-opacity duration-200'
        : 'z-[2500]'
    "
  >
    <ClipVideo v-if="clipSource" class="pointer-events-none absolute inset-0 z-[-3] h-full w-full object-cover opacity-75"
      :source="clipSource" :time="player.progress" :playing="player.isPlaying" @failed="failed" />
    <img
      v-else-if="s.backdrop === 'cover' && coverUrl"
      class="absolute z-[-3] inset-[calc(var(--lyrics-bg-blur)_*_-1.8)] opacity-[var(--lyrics-bg-opacity)] bg-center bg-cover [filter:blur(var(--lyrics-bg-blur))_saturate(1.35)] [transform:scale(1.08)] transition-[filter,opacity] duration-[500ms] ease-[ease] object-cover w-[120%] h-[120%]"
      :src="coverUrl" alt=""
    />
    <div
      v-else-if="s.backdrop === 'gradient'"
      class="absolute z-[-3] inset-0 opacity-[var(--lyrics-bg-opacity)] [background:radial-gradient(120%_90%_at_12%_0%,color-mix(in_srgb,var(--accent)_55%,transparent),transparent_62%),radial-gradient(110%_80%_at_100%_100%,color-mix(in_srgb,var(--accent)_32%,transparent),transparent_58%)]"
    />
    <div
      class="absolute z-[-2] inset-0 bg-black/35"
    />
    <canvas
      v-if="ambientOn"
      ref="vizCanvas"
      class="absolute z-[0] inset-[auto_0_0] w-full h-[34vh] pointer-events-none opacity-[0.4] [-webkit-mask-image:linear-gradient(to_top,#000_0%,transparent_100%)] [mask-image:linear-gradient(to_top,#000_0%,transparent_100%)]"
    />

    <div
      class="relative z-[3] grid items-center flex-none gap-[14px] h-[60px] px-[var(--space)] [grid-template-columns:minmax(0,1fr)_auto]"
      @mousedown="onHeadDrag"
    >
      <div class="flex items-center min-w-0 gap-[10px]">
        <div
          class="!rounded-[var(--art-radius)] w-[36px] h-[36px] flex-none rounded-[var(--radius-control)]  overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block"
        >
          <img
            v-if="coverUrl"
            loading="lazy"
            decoding="async"
            :src="coverUrl"
          />
          <Icon
            v-else
            name="ph:music-note"
            :size="16"
            class="text-[color:var(--fg-faint)]"
          />
        </div>
        <div class="min-w-[0]">
          <div
            class="truncate text-[calc(13px*var(--text-scale,1))] font-semibold cursor-pointer hover:text-[color:#fff] hover:underline"
            data-no-drag
            @click="openAlbum"
          >
            {{ player.current?.title || "Текст песни" }}
          </div>
          <div
            class="mt-[1px] text-[color:rgba(255,255,255,0.55)] text-[11.5px] truncate cursor-pointer hover:text-[color:#fff] hover:underline"
            data-no-drag
            @click="openArtist"
          >
            {{ artistLabel }}
          </div>
        </div>
      </div>

      <div class="flex items-center justify-end gap-[2px]">
        <button v-if="player.current && !player.current.id.startsWith('local:')" data-no-drag
          class="mr-2 flex items-center gap-1 rounded-lg px-2 py-1 text-xs hover:bg-white/10"
          :aria-pressed="!!clipSource" :disabled="clipBusy" @click="toggleClip">
          <Icon name="ph:video-camera" :size="16" />
          {{ clipBusy ? "Загрузка…" : clipSource ? "Обложка" : clipMessage || "Клип" }}
        </button>
        <div v-if="synced && clipSource" data-no-drag class="mr-2 flex items-center gap-1 text-xs tabular-nums">
          <button class="p-2" aria-label="Текст раньше" @click="player.setLyricsDelay(player.lyricsDelay - 100)">−</button>
          <button title="Сбросить сдвиг" @click="player.setLyricsDelay(0)">{{ (player.lyricsDelay / 1000).toFixed(1) }} с</button>
          <button class="p-2" aria-label="Текст позже" @click="player.setLyricsDelay(player.lyricsDelay + 100)">+</button>
        </div>
        <div
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass()"
          data-no-drag
          @click="player.loadLyrics(true)"
        >
          <Icon name="ph:repeat" :size="16" />
          <q-tooltip>Загрузить текст заново</q-tooltip>
        </div>
        <div
          v-if="player.current"
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass()"
          data-no-drag
        >
          <Icon name="ph:dots-three-vertical-bold" :size="18" />
          <TrackMenu :track="player.current" />
        </div>
        <div
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass(showSettings)"
          data-no-drag
          @click="showSettings = !showSettings"
        >
          <Icon name="ph:gear" :size="17" />
          <q-tooltip>Вид текста</q-tooltip>
        </div>
        <div
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass(player.lyricsFullscreen)"
          data-no-drag
          @click="player.toggleLyricsFullscreen()"
        >
          <Icon
            :name="
              player.lyricsFullscreen
                ? 'ph:copy'
                : 'ph:square'
            "
            :size="15"
          />
          <q-tooltip>
            {{
              player.lyricsFullscreen
                ? "Выйти из полного экрана"
                : "На полный экран"
            }}
          </q-tooltip>
        </div>
        <div
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass()"
          data-no-drag
          @click="player.openFullscreen()"
        >
          <Icon name="ph:images" :size="17" />
          <q-tooltip>Большая обложка</q-tooltip>
        </div>
        <div
          class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
          :class="iconBtnClass()"
          data-no-drag
          @click="player.toggleLyrics()"
        >
          <Icon name="ph:x" :size="18" />
        </div>
      </div>
    </div>

    <PanelTransition>
      <LyricsSettingsPanel v-if="showSettings" />
    </PanelTransition>

    <div
      v-if="player.lyricsLoading && !lines.length"
      class="flex items-center justify-center flex-auto flex-col gap-[8px] p-[24px] text-[color:rgba(255,255,255,0.62)] text-center relative z-[1]"
    >
      <q-spinner size="24px" color="primary" />
      <button
        type="button"
        class="mt-2 cursor-pointer rounded-lg border-0 bg-white/10 px-4 py-2 text-sm text-white transition-colors hover:bg-white/20"
        @click="player.setLyricsSource('auto', true)"
      >Поискать ещё раз</button>
    </div>

    <template v-else>
      <div
        class="flex-auto min-h-0 overflow-hidden gap-[clamp(40px,6vw,96px)] pt-[4px] px-[clamp(36px,6vw,104px)] pb-[10px] [grid-template-columns:minmax(240px,0.78fr)_minmax(360px,1.22fr)] relative z-[1] max-[980px]:px-[42px]"
        :class="
          artworkVisible
            ? 'grid max-[980px]:block'
            : 'flex justify-center max-[980px]:flex'
        "
        @wheel="onStageWheel"
      >
        <div
          v-if="artworkVisible"
          class="flex justify-center flex-col min-w-0 min-h-0 overflow-hidden max-[980px]:hidden"
        >
          <div
            class="group/artwork relative w-[min(100%,400px,46vh)] rounded-[var(--radius-card)] cursor-pointer aspect-square transition-transform duration-[800ms] ease-[cubic-bezier(0.2,0.8,0.2,1)] [&_img]:relative [&_img]:z-[1] [&_img]:w-full [&_img]:h-full [&_img]:rounded-[inherit] [&_img]:object-cover"
            :class="
              player.isPlaying && s.motion
                ? '[transform:scale(1)]'
                : '[transform:scale(0.97)]'
            "
            @click="player.toggleLyricsFullscreen()"
          >
            <video v-if="artwork && player.isPlaying" :key="artwork" :src="artwork" :poster="coverUrl"
              class="relative z-[1] block h-full w-full rounded-[inherit] object-cover" autoplay muted loop playsinline
              @error="broken = artwork" />
            <img v-else loading="lazy" decoding="async" :src="coverUrl" />
            <div
              class="absolute z-[2] top-[12px] right-[12px] flex flex-col gap-[8px] opacity-0 [transform:translateX(6px)] transition-[opacity,transform] duration-[180ms] ease-[ease] group-hover/artwork:opacity-100 group-hover/artwork:[transform:translateX(0)] group-focus-within/artwork:opacity-100 group-focus-within/artwork:[transform:translateX(0)]"
            >
              <button
                type="button"
                :class="laBtnClass(isLiked)"
                @click.stop="toggleLike"
              >
                <Icon
                  :name="
                    isLiked ? 'ph:heart-fill' : 'ph:heart'
                  "
                  :size="17"
                />
                <q-tooltip>
                  {{ isLiked ? "Убрать из любимых" : "Мне нравится" }}
                </q-tooltip>
              </button>
              <button
                type="button"
                :class="laBtnClass()"
                @click.stop="player.openFullscreen()"
              >
                <Icon name="ph:images" :size="17" />
                <q-tooltip>Большая обложка</q-tooltip>
              </button>
            </div>

            <div
              class="absolute z-[2] inset-[auto_0_0] flex items-center justify-center gap-[10px] pt-[18px] px-[14px] pb-[16px] rounded-[0_0_inherit_inherit] opacity-0 [background:linear-gradient(to_top,rgba(0,0,0,0.72),rgba(0,0,0,0.32)_58%,transparent)] [transform:translateY(8px)] transition-[opacity,transform] duration-[180ms] ease-[ease] group-hover/artwork:opacity-100 group-hover/artwork:[transform:translateY(0)] group-focus-within/artwork:opacity-100 group-focus-within/artwork:[transform:translateY(0)]"
            >
              <button
                type="button"
                :class="laBtnClass(player.shuffle)"
                @click.stop="player.toggleShuffle()"
              >
                <Icon name="ph:shuffle" :size="16" />
                <q-tooltip>Перемешать</q-tooltip>
              </button>
              <button
                type="button"
                :class="laBtnClass()"
                :disabled="!player.hasPrev"
                @click.stop="player.prev()"
              >
                <Icon name="ph:skip-back-fill" :size="18" />
              </button>
              <button
                type="button"
                :class="LA_BTN_MAIN_CLASS"
                @click.stop="player.toggle()"
              >
                <Icon
                  :name="
                    player.isPlaying
                      ? 'ph:pause-fill'
                      : 'ph:play-fill'
                  "
                  :size="22"
                />
              </button>
              <button
                type="button"
                :class="laBtnClass()"
                :disabled="!player.hasNext"
                @click.stop="player.next()"
              >
                <Icon name="ph:skip-forward-fill" :size="18" />
              </button>
              <button
                type="button"
                :class="laBtnClass(player.repeat !== 'off')"
                @click.stop="player.cycleRepeat()"
              >
                <Icon
                  :name="
                    player.repeat === 'one'
                      ? 'ph:repeat-once'
                      : 'ph:repeat'
                  "
                  :size="16"
                />
                <q-tooltip>Повтор</q-tooltip>
              </button>
            </div>
          </div>
          <div class="w-[min(100%,400px,46vh)] mt-[18px]">
            <div
              class="overflow-hidden text-[color:rgba(255,255,255,0.94)] text-[15px] font-[620] tracking-[-0.01em] text-ellipsis whitespace-nowrap"
            >
              {{ player.current?.title }}
            </div>
            <div class="mt-[1px] text-[color:rgba(255,255,255,0.55)] text-[11.5px] truncate">
              {{ artistLabel }}
            </div>
          </div>
        </div>

        <q-scroll-area
          ref="scroller"
          class="[container-type:size] [&_.q-scrollarea__container]:[overflow-anchor:none] h-full min-h-0 min-w-0 overscroll-contain [&_.q-scrollarea__container]:overscroll-contain"
          :class="
            [synced && '[mask-image:linear-gradient(to_bottom,transparent,black_12%,black_86%,transparent)]', artworkVisible
              ? 'max-[980px]:w-[min(760px,100%)] max-[980px]:mx-auto'
              : 'w-[min(860px,92%)] max-[980px]:mx-auto']
          "
        >
          <div
            ref="lyricsBody"
            class="min-h-full pr-[12px] pl-0"
            :class="[
              s.align === 'center'
                ? 'text-center'
                : s.align === 'right'
                  ? 'text-right'
                  : '',
              !synced ? 'pt-[24px] pb-[72px]' : 'py-[50cqh]',
            ]"
          >
            <div v-if="synced" class="relative">
              <div
                v-if="introDots"
                key="intro"
                ref="introLine"
                class="w-full px-0 py-[7px] text-[color:#fff] text-[length:var(--lyrics-size)] leading-[var(--lyrics-line-height,1.15)]"
              >
                <LyricsDots :progress="dotProgress" :motion="s.motion" />
              </div>
              <button
                v-for="(line, i) in lines"
                :key="i"
                :ref="(el) => setLineRef(el, i)"
                :class="lineClass(i)"
                @click="seekTo(line.time_ms)"
                @contextmenu.stop.prevent="onLineMenu($event, i)"
              >
                <span :class="annotationTextClass(i, i === player.activeLine)"
                  ><KaraokeText
                    v-if="karaoke && i === player.activeLine && line.text"
                    :text="(translateReplace && lineTranslation(i)) || line.text"
                    :progress="lineProgress"
                  /><template v-else-if="line.text">{{ (translateReplace && lineTranslation(i)) || line.text }}</template
                  ><LyricsDots
                    v-else-if="dotsAllowed(i)"
                    :progress="i === player.activeLine ? dotProgress : undefined"
                    :motion="s.motion"
                    :class="{ 'opacity-0': i < player.activeLine }"
                  /></span
                ><span
                  v-if="lineAnnotations[i]"
                  :class="noteClass()"
                  title="Разбор строки"
                  @click.stop="openAnnotation(lineAnnotations[i])"
                >
                  <Icon name="ph:info" :size="10" />
                </span>
                <span
                  v-if="!translateReplace && lineTranslation(i)"
                  class="block mt-[0.18em] text-[0.62em] font-medium leading-[1.25] opacity-[0.66] italic"
                  >{{ lineTranslation(i) }}</span
                >
              </button>
            </div>
            <div
              v-else
              class="max-w-[700px] text-[color:rgba(255,255,255,0.88)] text-[clamp(16px,var(--lyrics-size)*0.56,26px)] font-[number:var(--lyrics-weight,480)] tracking-[-0.012em] leading-[calc(var(--lyrics-line-height,1.18)*1.32)] select-text [font-family:var(--lyrics-font,inherit)]"
              :class="
                s.align === 'center'
                  ? 'mx-auto my-0 text-center'
                  : s.align === 'right'
                    ? 'ml-auto text-right'
                    : ''
              "
            >
              <p
                v-for="(line, i) in lines"
                :key="i"
                :class="[
                  isPart(line.text)
                    ? 'min-h-[1em] mt-[22px] mx-0 mb-[9px] p-0 text-[color:rgba(255,255,255,0.5)] text-[0.52em] font-[760] tracking-[0.1em] leading-[1.2] uppercase first:mt-0'
                    : 'min-h-[1em] mt-0 mx-0 mb-[7px] p-0',
                  !isPart(line.text) && lineAnnotations[i]
                    ? 'group/line cursor-pointer'
                    : '',
                ]"
                @click="
                  !isPart(line.text) &&
                  lineAnnotations[i] &&
                  openAnnotation(lineAnnotations[i])
                "
                @contextmenu.stop.prevent="onLineMenu($event, i)"
              >
                <span :class="annotationTextClass(i, false)">{{
                  !isPart(line.text) && translateReplace && lineTranslation(i)
                    ? lineTranslation(i)
                    : partLabel(line.text)
                }}</span>
                <span
                  v-if="!isPart(line.text) && lineAnnotations[i]"
                  :class="noteClass()"
                  title="Разбор строки"
                  @click.stop="openAnnotation(lineAnnotations[i])"
                >
                  <Icon name="ph:info" :size="10" />
                </span>
                <span
                  v-if="
                    !isPart(line.text) &&
                    !translateReplace &&
                    lineTranslation(i)
                  "
                  class="block mt-[0.18em] text-[0.62em] font-medium leading-[1.25] opacity-[0.66] italic"
                  >{{ lineTranslation(i) }}</span
                >
              </p>
            </div>
          </div>
        </q-scroll-area>
      </div>

      <div
        v-if="footVisible"
        class="relative z-[2] flex items-center flex-none flex-wrap gap-y-[6px] gap-x-[16px] pt-[8px] px-[clamp(36px,6vw,104px)] pb-[14px] text-[color:rgba(255,255,255,0.34)] text-[11.5px] leading-[1.5] [&_b]:text-[color:rgba(255,255,255,0.56)] [&_b]:font-[560]"
      >
        <span v-if="originTag && ui.settings.lyricsShowOrigin"
          ><b>{{ originTag }}</b></span
        >

        <template v-if="creditsVisible">
          <span v-if="credits.length" class="flex items-center flex-wrap gap-[6px]">
            <button
              v-for="person in credits"
              :key="`${person.id}-${person.role}-${person.name}`"
              type="button"
              class="inline-flex items-center gap-[6px] pt-[4px] pr-[10px] pb-[4px] pl-[4px] rounded-[calc(var(--radius)*1.5)] bg-[rgba(255,255,255,0.07)] text-[color:rgba(255,255,255,0.72)] text-[11.5px] cursor-pointer border-0 transition-[background,color] duration-[160ms] ease-[ease] hover:bg-[rgba(255,255,255,0.14)] hover:text-[color:#fff] [&_img]:w-[18px] [&_img]:h-[18px] [&_img]:rounded-full [&_img]:object-cover [&_i]:text-[color:rgba(255,255,255,0.42)] [&_i]:text-[10.5px] [&_i]:not-italic select-none"
              @click="openPerson(person)"
            >
              <img v-if="person.image" :src="person.image" alt="" />
              <span
                v-else
                class="grid w-[18px] h-[18px] rounded-[calc(var(--radius)*0.75)] bg-[rgba(255,255,255,0.12)] text-[9.5px] font-bold place-items-center"
                >{{ person.name.slice(0, 1) }}</span
              >
              <span>{{ person.name }}</span>
              <i>{{ person.role }}</i>
            </button>
          </span>
          <span v-else-if="writers"
            >Авторы: <b>{{ writers }}</b></span
          >
        </template>
      </div>
    </template>

    <PanelTransition>
      <button
        v-if="hint"
        ref="hintEl"
        type="button"
        class="fixed z-[3200] inline-flex items-center gap-[7px] px-[11px] py-[7px] border border-solid border-[color:var(--line)] rounded-[var(--radius-item)] bg-[var(--surface)] text-[color:var(--fg)] text-[12.5px] cursor-pointer [box-shadow:0_14px_34px_var(--shadow-soft)] hover:bg-[var(--hover)] select-none left-[attr(data-x_px)] top-[attr(data-y_px)]"
        :data-x="hint.x" :data-y="hint.y"
        @click.stop="openHint"
      >
        <Icon name="ph:info" :size="14" />
        <span>Разбор строки</span>
      </button>
    </PanelTransition>

    <q-dialog transition-show="fade" transition-hide="fade" :transition-duration="220" v-model="annotationOpen">
      <div
        class="w-[min(460px,92vw)] pt-[14px] px-[16px] pb-[14px] border border-solid border-[color:var(--line)] rounded-[var(--radius)] bg-[var(--surface)] text-[color:var(--fg)]"
      >
        <div class="flex items-center justify-between gap-[10px] mb-[10px]">
          <div
            class="min-w-0 text-[color:var(--fg-dim)] text-[12.5px] font-[560] truncate"
          >
            {{ player.current?.title }}
          </div>
          <div
            class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[calc(var(--radius)*1.5)]"
            :class="iconBtnClass()"
            @click="annotationOpen = false"
          >
            <Icon name="ph:x" :size="16" />
          </div>
        </div>
        <div
          v-if="activeAnnotation"
          class="mb-[10px] text-[color:var(--fg)] text-[14.5px] font-[560] leading-[1.45] whitespace-pre-line"
        >
          {{ activeAnnotation.fragment }}
        </div>
        <p
          v-if="activeAnnotation"
          class="m-0 text-[color:var(--fg-dim)] text-[13.5px] leading-[1.6] whitespace-pre-line"
        >
          {{ activeAnnotation.text }}
        </p>
        <div
          class="flex items-center justify-between gap-[12px] mt-[14px] pt-[10px] text-[color:var(--fg-faint)] text-[11.5px] [border-top:1px_solid_var(--line)]"
        >
          <span class="min-w-0 truncate">
            {{
              activeAnnotation?.authors?.length
                ? activeAnnotation.authors.map((a) => a.name).join(", ")
                : "Genius"
            }}
          </span>
          <a
            v-if="activeAnnotation?.url"
            class="flex-none text-[color:var(--fg-dim)] cursor-pointer hover:text-[color:var(--fg)] hover:underline"
            @click.prevent="openUrl(activeAnnotation.url)"
            >Источник</a
          >
        </div>
      </div>
    </q-dialog>

    <TrackMenu
      v-if="player.current"
      :track="player.current"
      :context-menu="true"
    />
  </div>
</template>

<script setup lang="ts">
import ClipVideo from "@/components/player/ClipVideo.vue";
import { useLyricsVideo } from "@/lib/useLyricsVideo";
import PanelTransition from "@/components/common/PanelTransition.vue";
import { lyricTime, seekTime } from "@/lib/lyricsTiming";
import { computed, onBeforeUnmount, ref, watch } from "vue";
import type { QScrollArea } from "quasar";
import { useRoute, useRouter } from "vue-router";
import LyricsDots from "./LyricsDots.vue";
import KaraokeText from "./KaraokeText.vue";
import LyricsSettingsPanel from "@/components/player/LyricsSettingsPanel.vue";
import TrackMenu from "@/components/common/TrackMenu.vue";
import { api } from "@/api/client";
import type { GeniusQuote } from "@/api/types";
import { audio } from "@/lib/audio";
import { useVisualizer } from "@/composables/useVisualizer";
import { artistNames } from "@/lib/format";
import { ORIGIN_LABEL } from "@/lib/lyricsSource";
import { startWindowDrag } from "@/lib/window";
import { useGeniusStore } from "@/stores/genius";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";
import { useUiStore } from "@/stores/ui/index";

type Credit = { id: number; name: string; role: string; image: string };


const player = usePlayerStore();
const { artwork, broken, source: clipSource, busy: clipBusy, message: clipMessage, failed, toggle: toggleClip } = useLyricsVideo();
const router = useRouter();
const route = useRoute();
const ui = useUiStore();
const genius = useGeniusStore();
const library = useLibraryStore();

const s = computed(() => ({
  fontSize: ui.settings.lyricsFontSize,
  lineHeight: ui.settings.lyricsLineHeight,
  weight: ui.settings.lyricsWeight,
  backgroundBlur: ui.settings.lyricsBackgroundBlur,
  backgroundOpacity: ui.settings.lyricsBackgroundOpacity,
  lineBlur: ui.settings.lyricsLineBlur,
  inactive: ui.settings.lyricsInactive,
  align: ui.settings.lyricsAlign,
  backdrop: ui.settings.lyricsBackdrop,
  highlight: ui.settings.lyricsHighlight,
  glow: ui.settings.lyricsGlow,
  showArtwork: ui.settings.lyricsShowArtwork,
  motion: ui.settings.lyricsMotion && ui.settings.animations,
  annotations: ui.settings.lyricsAnnotations,
  annotationMark: ui.settings.lyricsAnnotationMark,
}));

const markMode = computed(() =>
  s.value.annotations ? s.value.annotationMark : "off",
);

const showSettings = ref(false);
const scroller = ref<QScrollArea | null>(null);
const lyricsBody = ref<HTMLElement | null>(null);
const introLine = ref<HTMLElement | null>(null);
const lineRefs = ref<Array<HTMLElement | null>>([]);

const ARTWORK_MIN_WIDTH = 900;
const root = ref<HTMLElement | null>(null);
const panelWidth = ref(1400);
let sizeObserver: ResizeObserver | null = null;

watch(root, (el) => {
  sizeObserver?.disconnect();
  sizeObserver = null;
  if (!el || typeof ResizeObserver === "undefined") return;
  panelWidth.value = el.clientWidth || panelWidth.value;
  sizeObserver = new ResizeObserver((entries) => {
    const width = entries[0]?.contentRect.width;
    if (width) panelWidth.value = width;
  });
  sizeObserver.observe(el);
});

onBeforeUnmount(() => {
  sizeObserver?.disconnect();
  sizeObserver = null;
});

const lines = computed(() => player.lyrics?.lines || []);
const synced = computed(() => Boolean(player.lyrics?.synced));

const coverUrl = computed(() => {
  const track = player.current;
  const url = track?.cover_url_large || track?.cover_url || "";
  return url.replace(/\/\d+x\d+(?=$|\?)/, "/1000x1000");
});
const artistLabel = computed(() =>
  player.current ? artistNames(player.current.artists) : "",
);
const writers = computed(() => player.lyrics?.writers?.join(", ") || "");

const artworkVisible = computed(
  () =>
    !clipSource.value && s.value.showArtwork &&
    Boolean(coverUrl.value) &&
    panelWidth.value >= ARTWORK_MIN_WIDTH,
);

const isLiked = computed(() =>
  player.current ? library.liked(player.current.id) : false,
);

function toggleLike() {
  if (player.current) void library.toggleLike(player.current);
}

const credits = computed<Credit[]>(() => {
  const current = player.current;
  if (!current || genius.songKey !== String(current.id)) return [];
  return (genius.songCredits as Credit[])
    .filter((person) => person.id > 0)
    .slice(0, 8);
});

function openPerson(person: Credit) {
  void router.push({
    name: "genius-artist",
    params: { id: String(person.id) },
    query: { role: person.role },
  });
}

const annotations = computed<GeniusQuote[]>(() => {
  const current = player.current;
  if (!current || genius.songKey !== String(current.id)) return [];
  return genius.song?.quotes || [];
});

function normText(value: string): string {
  return (value || "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N} ]+/gu, " ")
    .replace(/\s+/g, " ")
    .trim();
}

function annotationFor(text: string): GeniusQuote | null {
  const line = normText(text);
  if (line.length < 6) return null;

  for (const quote of annotations.value) {
    const frag = normText(quote.fragment);
    if (!frag) continue;
    if (frag.includes(line) || line.includes(frag)) return quote;

    const parts = (quote.fragment || "")
      .split(/\r?\n/)
      .map(normText)
      .filter((part) => part.length >= 6);
    if (parts.some((part) => part === line || part.includes(line))) {
      return quote;
    }
  }
  return null;
}

const lineAnnotations = computed<Array<GeniusQuote | null>>(() => {
  if (!s.value.annotations) return lines.value.map(() => null);
  return lines.value.map((line) => annotationFor(line.text));
});

const activeAnnotation = ref<GeniusQuote | null>(null);
const annotationOpen = computed({
  get: () => !!activeAnnotation.value,
  set: (value: boolean) => {
    if (!value) activeAnnotation.value = null;
  },
});

function openAnnotation(quote: GeniusQuote | null) {
  if (quote) activeAnnotation.value = quote;
  hint.value = null;
}

const hintEl = ref<HTMLElement | null>(null);
const hint = ref<{ x: number; y: number; quote: GeniusQuote } | null>(null);

function onLineMenu(event: MouseEvent, index: number) {
  const quote = lineAnnotations.value[index];
  if (!quote) {
    hint.value = null;
    return;
  }
  hint.value = {
    x: Math.min(event.clientX, window.innerWidth - 190),
    y: Math.min(event.clientY, window.innerHeight - 60),
    quote,
  };
}

function openHint() {
  openAnnotation(hint.value?.quote ?? null);
}

function closeHint(event?: Event) {
  if (!hint.value) return;
  const el = hintEl.value;
  if (event && el && event.composedPath().includes(el)) return;
  hint.value = null;
}

function onHintKey(event: KeyboardEvent) {
  if (event.key === "Escape") hint.value = null;
}

window.addEventListener("pointerdown", closeHint);
window.addEventListener("wheel", closeHint, { passive: true });
window.addEventListener("keydown", onHintKey);

onBeforeUnmount(() => {
  window.removeEventListener("pointerdown", closeHint);
  window.removeEventListener("wheel", closeHint);
  window.removeEventListener("keydown", onHintKey);
});

watch(
  () => player.current?.id,
  () => {
    hint.value = null;
    activeAnnotation.value = null;
  },
);

function openUrl(url: string) {
  if (url) void api.openExternal(url);
}

watch(
  () => [player.showLyrics, player.current?.id] as const,
  ([shown, id]) => {
    if (shown && id && genius.ready && ui.settings.lyricsProviders.includes("genius")) void genius.fetchSong(player.current);
  },
  { immediate: true },
);

function isPart(text: string): boolean {
  const value = (text || "").trim();
  return value.length > 2 && value.startsWith("[") && value.endsWith("]");
}

function partLabel(text: string): string {
  const value = (text || "").trim();
  return isPart(value) ? value.slice(1, -1).trim() : text;
}

const originTag = computed(() => {
  const origin = player.lyricsOrigin;
  if (!origin || !lines.value.length) return "";
  return ORIGIN_LABEL[origin];
});

const creditsVisible = computed(
  () =>
    ui.settings.lyricsShowCredits &&
    (credits.value.length > 0 || Boolean(writers.value)),
);

const footVisible = computed(
  () =>
    creditsVisible.value ||
    (ui.settings.lyricsShowOrigin && Boolean(originTag.value)),
);

const vizCanvas = ref<HTMLCanvasElement | null>(null);
const ambientOn = computed(
  () =>
    player.showLyrics &&
    player.lyricsFullscreen &&
    ui.settings.lyricsVisualizer,
);
useVisualizer(vizCanvas, () => ambientOn.value, { bars: 64 });

const translateReplace = computed(
  () => ui.settings.lyricsTranslateMode === "replace",
);

function lineTranslation(i: number): string {
  if (!ui.settings.lyricsTranslate) return "";
  const tr = player.lyricsTranslation?.[i];
  if (!tr) return "";
  const trimmed = tr.trim();
  if (!trimmed) return "";
  const orig = (lines.value[i]?.text || "").trim();
  if (trimmed.toLowerCase() === orig.toLowerCase()) return "";
  return trimmed;
}

const fill = ref(0);
const karaoke = computed(
  () => s.value.highlight === "karaoke" && synced.value && player.showLyrics,
);

const lineProgress = () => fill.value;
const lineEffect = computed(() => {
  if (!s.value.motion) return "";
  if (!karaoke.value) return "motion-safe:transition-[color,filter,opacity,transform] duration-[420ms] ease-out";
  switch (ui.settings.lyricsLineEffect) {
    case "spring":
      return "motion-safe:transition-[color,filter,opacity,transform] duration-[540ms] ease-[cubic-bezier(0.22,1.45,0.36,1)]";
    case "slide":
      return "motion-safe:transition-[color,filter,opacity,transform] duration-[380ms] ease-out";
    case "fade":
      return "motion-safe:transition-[color,filter,opacity] duration-[360ms] ease-in-out";
  }
});

const DOTS_MIN_GAP = 4000;
const DOTS_LEAD = 700;
const DOTS_TAIL = 780;

const dotsFill = ref(0);
const dotProgress = () => dotsFill.value;

function gapProgress(elapsed: number, total: number): number {
  const usable = total - DOTS_LEAD - DOTS_TAIL;
  if (usable <= 0) return 0;
  return Math.max(0, ((elapsed - DOTS_LEAD) / usable) * 100);
}

function dotsAllowed(i: number): boolean {
  const list = lines.value;
  const next = list[i + 1];
  return !!next && next.time_ms - list[i].time_ms >= DOTS_MIN_GAP;
}

const tickOn = computed(() =>
  player.showLyrics && synced.value && (karaoke.value || (player.activeLine < 0
    ? introDots.value
    : !lines.value[player.activeLine]?.text && dotsAllowed(player.activeLine))),
);

const introDots = computed(
  () =>
    synced.value &&
    player.activeLine < 0 &&
    (lines.value[0]?.time_ms ?? 0) >= DOTS_MIN_GAP,
);

let raf = 0;

function tick() {
  const index = player.activeLine;
  const list = lines.value;
  const line = index >= 0 ? list[index] : null;
  const now = lyricTime(audio.currentTime, player.lyricsDelay);
  if (line) {
    const start = line.time_ms;
    const end = list[index + 1]?.time_ms ?? start + 4200;
    const span = Math.max(1, end - start);
    fill.value = Math.min(1, Math.max(0, (now - start) / span));
    dotsFill.value = line.text ? 0 : gapProgress(now - start, end - start);
  } else {
    fill.value = 0;
    const first = list[0]?.time_ms ?? 0;
    dotsFill.value = first > 0 ? gapProgress(now, first) : 0;
  }
  raf = player.isPlaying ? requestAnimationFrame(tick) : 0;
}

function stopTick() {
  if (raf) cancelAnimationFrame(raf);
  raf = 0;
  fill.value = 0;
  dotsFill.value = 0;
}

watch(
  [tickOn, () => player.isPlaying, () => player.isPlaying ? null : player.progress, () => player.lyricsDelay, () => player.activeLine],
  ([on]) => {
    stopTick();
    if (on) tick();
  },
  { immediate: true },
);

onBeforeUnmount(stopTick);

function onHeadDrag(event: MouseEvent) {
  if (!player.lyricsFullscreen) return;
  void startWindowDrag(event);
}

function openAlbum() {
  const id = player.current?.album_id;
  if (id) void router.push(`/album/${id}`);
}

function openArtist() {
  const id = player.current?.artists[0]?.id;
  if (id) void router.push(`/artist/${id}`);
}

function setLineRef(el: unknown, i: number) {
  lineRefs.value[i] = (el as HTMLElement | null) ?? null;
}

function seekTo(ms: number) {
  if (synced.value && ms >= 0) player.seek(seekTime(ms, player.lyricsDelay));
}

const ICON_BTN_BASE =
  "flex w-[30px] h-[30px] items-center justify-center rounded-[calc(var(--radius)*1.5)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)]";

function iconBtnClass(active = false) {
  return active
    ? `${ICON_BTN_BASE} text-[color:var(--accent)] hover:text-[color:var(--accent)]`
    : `${ICON_BTN_BASE} text-[color:var(--fg-faint)] hover:text-[color:var(--fg)]`;
}

const LA_BTN_BASE =
  "grid w-[38px] h-[38px] rounded-[calc(var(--radius)*1.5)] bg-[rgba(255,255,255,0.16)] cursor-pointer place-items-center border-0 backdrop-blur-[8px] transition-[background,transform] duration-[160ms] ease-[ease] enabled:hover:bg-[rgba(255,255,255,0.28)] enabled:hover:[transform:scale(1.06)] disabled:opacity-[0.35] disabled:cursor-default select-none";

function laBtnClass(active = false) {
  return active
    ? `${LA_BTN_BASE} on text-[color:var(--accent,#ff4d63)]`
    : `${LA_BTN_BASE} text-[color:#fff]`;
}

const LA_BTN_MAIN_CLASS =
  "grid w-[52px] h-[52px] rounded-[calc(var(--radius)*2.5)] bg-[#fff] text-[color:#111] cursor-pointer place-items-center border-0 backdrop-blur-[8px] transition-[background,transform] duration-[160ms] ease-[ease] enabled:hover:bg-[#fff] enabled:hover:[transform:scale(1.06)] disabled:opacity-[0.35] disabled:cursor-default select-none";

const LINE_BASE =
  "group/line block w-full m-0 px-0 py-[0.29em] border-0 focus-visible:outline-white/50 motion-reduce:transition-none [overflow-wrap:anywhere] bg-transparent cursor-pointer text-[length:var(--lyrics-size)] font-[number:var(--lyrics-weight,700)] tracking-[-0.03em] leading-[var(--lyrics-line-height,1.15)] [font-family:var(--lyrics-font,inherit)]";

const NOTE_BASE =
  "inline-flex items-center justify-center w-[0.72em] h-[0.72em] ml-[0.18em] mr-[-0.9em] rounded-full text-current cursor-pointer [vertical-align:0.14em] transition-[opacity,background] duration-[180ms] ease-[ease] hover:bg-[rgba(255,255,255,0.14)]";

function noteClass() {
  if (markMode.value === "off") return `${NOTE_BASE} hidden`;
  if (markMode.value === "dot") {
    return `${NOTE_BASE} opacity-[0.42]`;
  }
  return `${NOTE_BASE} opacity-0 group-hover/line:opacity-[0.55]`;
}

function annotationTextClass(i: number, active: boolean) {
  if (!lineAnnotations.value[i]) return "";
  if (markMode.value === "underline") {
    return "underline underline-offset-[0.18em] opacity-[0.999] [text-decoration-color:currentColor] [text-decoration-thickness:0.055em]";
  }
  if (markMode.value === "tint") {
    const common =
      "px-[0.12em] py-[0.02em] mx-[-0.12em] my-0 rounded-[0.16em] [box-decoration-break:clone] [-webkit-box-decoration-break:clone]";
    if (active) {
      return `${common} bg-[color-mix(in_srgb,var(--accent)_26%,transparent)]`;
    }
    if (!synced.value) {
      return `${common} bg-[color-mix(in_srgb,var(--accent)_16%,transparent)] group-hover/line:bg-[color-mix(in_srgb,var(--accent)_26%,transparent)]`;
    }
    return `${common} bg-[color-mix(in_srgb,var(--accent)_16%,transparent)]`;
  }
  return "";
}

function lineClass(i: number) {
  const active = player.activeLine;
  const distance = synced.value && active >= 0 ? Math.abs(i - active) : Infinity;
  const on = distance === 0;
  const align = s.value.align === "center" ? "text-center origin-center"
    : s.value.align === "right" ? "text-right origin-right" : "text-left origin-left";
  const effect = karaoke.value ? ui.settings.lyricsLineEffect : null;
  return [
    LINE_BASE,
    align,
    lineEffect.value,
    s.value.motion && on && !effect && "motion-safe:scale-[1.015]",
    s.value.motion && on && effect === "spring" && "motion-safe:scale-[1.035]",
    s.value.motion && !on && effect === "slide" && "motion-safe:translate-x-2",
    s.value.motion && !on && effect === "fade" && "motion-safe:opacity-75 hover:opacity-100",
    on && s.value.glow && "[text-shadow:0_3px_22px_rgba(255,255,255,0.24)]",
    on ? (s.value.highlight === "accent" ? "text-[color:var(--accent)]" : "text-white")
      : !synced.value ? "text-white/80"
      : distance === 1 ? "text-[color:rgba(255,255,255,calc(var(--lyrics-inactive,0.32)_+_0.18))]"
      : "text-[color:rgba(255,255,255,var(--lyrics-inactive,0.32))] [filter:blur(var(--lyrics-line-blur))]",
    !on && "hover:text-white hover:[filter:none] focus-visible:text-white focus-visible:[filter:none]",
  ];
}

function onStageWheel(event: WheelEvent) {
  const area = scroller.value;
  if (!area) return;
  const target = area.getScrollTarget() as HTMLElement | null;
  if (!target) return;
  const max = target.scrollHeight - target.clientHeight;
  if (max <= 0) return;
  event.preventDefault();
  event.stopPropagation();
  let step = event.deltaY;
  if (event.deltaMode === 1) step *= 18;
  else if (event.deltaMode === 2) step *= target.clientHeight;
  target.scrollTop = Math.min(max, Math.max(0, target.scrollTop + step));
}

function centerLine(animate = false) {
  const viewport = scroller.value?.getScrollTarget() as HTMLElement | undefined;
  if (!viewport || !synced.value) return;
  const i = player.activeLine;
  const line = i < 0 ? introLine.value ?? lineRefs.value[0] : lineRefs.value[i];
  if (!line || !viewport.clientHeight) return;
  const bounds = line.getBoundingClientRect();
  const offset = bounds.top + bounds.height / 2
    - viewport.getBoundingClientRect().top - viewport.clientHeight / 2;
  const smooth = animate && s.value.motion && !matchMedia("(prefers-reduced-motion: reduce)").matches;
  viewport.scrollTo({ top: viewport.scrollTop + offset, behavior: smooth ? "smooth" : "instant" });
}

watch(
  [() => player.activeLine, scroller, lines, karaoke],
  ([i, area, list, mode], previous) => {
    centerLine(previous?.[1] === area && previous[2] === list && previous[3] === mode && previous[0] !== i);
  },
  { flush: "post" },
);

watch([scroller, lyricsBody], ([area, body], _, onCleanup) => {
  const viewport = area?.getScrollTarget();
  if (!viewport || !body || typeof ResizeObserver === "undefined") return;
  const observer = new ResizeObserver(() => centerLine());
  observer.observe(viewport);
  observer.observe(body);
  onCleanup(() => observer.disconnect());
}, { flush: "post" });

watch(
  () => route.fullPath,
  () => {
    if (player.lyricsFullscreen) player.closeLyrics();
  },
);
</script>
