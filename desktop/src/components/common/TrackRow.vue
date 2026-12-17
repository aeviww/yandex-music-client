<template>
  <div
    class="group flex items-center gap-[14px] h-[var(--track-height)] px-3 py-0 rounded-[var(--radius-item)] tabular-nums transition-[background] duration-200 ease-out max-[1180px]:gap-[11px] max-[900px]:gap-[10px] max-[900px]:px-[8px] hover:bg-[var(--surface)]"
    :class="[
      selected
        ? 'bg-[color-mix(in_srgb,var(--fg)_10%,transparent)] hover:bg-[color-mix(in_srgb,var(--fg)_14%,transparent)]'
        : dropTarget
          ? 'bg-[color-mix(in_srgb,var(--accent)_13%,var(--surface))]'
          : isCurrent
            ? 'bg-[color-mix(in_srgb,var(--accent)_7%,var(--bg))] text-[color:var(--accent)] hover:bg-[var(--surface)]'
            : 'hover:bg-[var(--surface)]',
      dropTarget && '!shadow-[inset_0_2px_0_var(--accent)]',
      dragging && 'opacity-[0.36] scale-[0.99]',
      isDisliked &&
        'opacity-[0.42] grayscale-[0.6] hover:opacity-[0.75] hover:grayscale-0',
    ]"
    :data-track-index="index"
    @dblclick="emit('play')"
    @click="onRowClick"
  >
    <div
      v-if="reorderable"
      class="w-[26px] flex items-center justify-center flex-none touch-none cursor-grab text-[color:var(--fg-faint)] opacity-[0.7] transition-[color,opacity] duration-[120ms] hover:text-[color:var(--fg)] hover:opacity-[1] active:cursor-grabbing"
      title="Перетащить трек"
      @pointerdown.stop.prevent="emit('reorderStart', index, $event)"
    >
      <Icon name="mingcute:dots-line" :size="17" />
    </div>

    <button
      v-if="selectable"
      class="flex w-[16px] h-[16px] flex-none items-center justify-center border border-solid rounded-[calc(var(--radius)*0.4167)] text-[color:#fff] group-hover:opacity-[1] active:scale-95 [transition:opacity_0.14s_ease,background_0.12s_ease,border-color_0.12s_ease,transform_0.24s_cubic-bezier(0.34,1.56,0.64,1)]"
      :class="
        selected
          ? '!text-[color:var(--on-accent)] border-[color:var(--accent)] bg-[var(--accent)] opacity-[1]'
          : 'border-[color:var(--line)] bg-[var(--surface-2)] opacity-[0.28]'
      "
      type="button"
      :title="selected ? 'Снять выделение' : 'Выделить трек'"
      @click.stop="emit('toggleSelect', $event)"
    >
      <Icon v-if="selected" name="mingcute:check-line" :size="13" />
    </button>

    <div
      class="relative flex h-[20px] w-[20px] flex-none items-center justify-center"
    >
      <div
        v-if="showIndex"
        class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))] transition-opacity duration-150 group-hover:opacity-0"
      >
        {{ index + 1 }}
      </div>
      <div
        class="absolute inset-0 flex cursor-pointer items-center justify-center text-[color:var(--fg)] opacity-0 transition-[opacity,transform] duration-150 ease-[cubic-bezier(0.34,1.56,0.64,1)] group-hover:opacity-100 active:scale-[0.78]"
        @click.stop="onPlayClick"
      >
        <Icon
          :name="isCurrent && player.isPlaying ? 'mingcute:pause-fill' : 'mingcute:play-fill'"
          :size="16"
        />
      </div>
    </div>

    <div
      v-if="showCover"
      class="!rounded-[var(--art-radius)] size-[34px] rounded-[var(--radius-item)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block"
    >
      <img
        loading="lazy"
        decoding="async"
        v-if="track.cover_url"
        :src="track.cover_url"
      />
      <Icon
        v-else
        name="mingcute:music-line"
        :size="15"
        class="text-[color:var(--fg-faint)]"
      />
    </div>

    <div class="min-w-0 flex-1 min-w-[0]">
      <div class="flex items-center gap-[6px] min-w-0">
        <TrackTitle
          :track="track"
          class="truncate text-[calc(13px*var(--text-scale,1))] font-medium"
        />
        <AiTag :show="isAi" />

        <Icon
          v-if="downloaded"
          name="mingcute:download-2-line"
          :size="13"
          class="text-[color:var(--fg-faint)] flex-none"
        />

        <div
          v-if="isDisliked"
          class="flex items-center text-[color:var(--fg-faint)]"
        >
          <Icon name="mingcute:heart-crack-line" :size="13" />
          <q-tooltip>Отмечен как «Не нравится»</q-tooltip>
        </div>

        <div
          class="flex w-[22px] h-[22px] flex-none items-center justify-center rounded-[calc(var(--radius)*0.5)] text-[color:var(--fg-faint)] cursor-pointer select-none opacity-0 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] group-hover:opacity-[1] group-focus-within:opacity-100 [transition:opacity_0.14s_ease,transform_0.24s_cubic-bezier(0.34,1.56,0.64,1)] active:scale-95 p-0 border-0 appearance-none duration-[120ms]"
          @click.stop
        >
          <Icon name="mingcute:more-1-fill" :size="15" />
          <q-tooltip>Действия с треком</q-tooltip>
          <TrackMenu
            :track="track"
            :playlist-kind="playlistKind"
            @remove="emit('remove')"
          />
        </div>
      </div>
      <div
        class="text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] truncate"
      >
        <ArtistsLine :artists="track.artists" />
      </div>
    </div>

    <div
      v-if="showAlbum"
      class="text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] truncate max-[1023px]:hidden w-[clamp(100px,14vw,190px)]"
    >
      <span
        v-if="track.album_id"
        v-copyable
        class="cursor-pointer hover:text-[color:var(--accent)] hover:underline"
        @click.stop="openAlbum(track.album_id)"
      >
        {{ track.album_title }}
      </span>
      <span v-else v-copyable>{{ track.album_title }}</span>
    </div>

    <div class="flex w-[84px] items-center justify-end gap-[2px] flex-none invisible group-hover:visible">
      <div
        v-if="reorderable"
        class="flex w-[27px] h-[27px] items-center justify-center rounded-[var(--radius-control)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
        @click.stop="emit('remove')"
      >
        <Icon name="mingcute:delete-2-line" :size="17" />
        <q-tooltip>Удалить из плейлиста</q-tooltip>
      </div>

      <div
        class="flex w-[27px] h-[27px] items-center justify-center rounded-[var(--radius-control)] cursor-pointer select-none transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)] text-[color:var(--fg-faint)] p-0 border-0 appearance-none hover:text-[color:var(--fg)]"
        :class="
          isLiked
            ? 'text-[color:var(--accent)]'
            : 'text-[color:var(--fg-faint)] hover:text-[color:var(--fg)]'
        "
        @click.stop="library.toggleLike(track)"
      >
        <Icon :name="isLiked ? 'mingcute:heart-fill' : 'mingcute:heart-line'" :size="17" />
        <q-tooltip>{{
          isLiked ? "Убрать из «Мне нравится»" : "Нравится"
        }}</q-tooltip>
      </div>

      <div
        class="flex w-[27px] h-[27px] items-center justify-center rounded-[var(--radius-control)] text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
        @click.stop
      >
        <Icon name="mingcute:more-1-fill" :size="17" />
        <TrackMenu
          :track="track"
          :playlist-kind="playlistKind"
          @remove="emit('remove')"
        />
      </div>
    </div>

    <div
      class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))] w-[40px] text-right flex-none"
    >
      {{ formatDuration(track.duration_ms) }}
    </div>

    <TrackMenu
      :context-menu="true"
      :track="track"
      :playlist-kind="playlistKind"
      @remove="emit('remove')"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, watch } from "vue";
import { useRouter } from "vue-router";
import ArtistsLine from "@/components/common/ArtistsLine.vue";
import AiTag from "@/components/common/AiTag.vue";
import TrackMenu from "@/components/common/TrackMenu.vue";
import TrackTitle from "@/components/common/TrackTitle.vue";
import type { Track } from "@/api/types";
import { formatDuration } from "@/lib/format";
import { ensureAiArtists, isAiArtist } from "@/lib/aiTag";
import { vCopyable } from "@/lib/copyable";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

const props = withDefaults(
  defineProps<{
    track: Track;
    index: number;
    showCover?: boolean;
    showAlbum?: boolean;
    showIndex?: boolean;
    playlistKind?: number | string | null;
    dragging?: boolean;
    dropTarget?: boolean;
    selectable?: boolean;
    selected?: boolean;
    downloaded?: boolean;
  }>(),
  {
    showCover: true,
    showAlbum: true,
    showIndex: true,
    playlistKind: null,
    dragging: false,
    dropTarget: false,
    selectable: false,
    selected: false,
    downloaded: false,
  },
);

const emit = defineEmits<{
  play: [];
  remove: [];
  reorderStart: [number, PointerEvent];
  toggleSelect: [MouseEvent];
}>();

function onRowClick(event: MouseEvent) {
  if (!props.selectable) return;
  if (props.selected || event.ctrlKey || event.metaKey || event.shiftKey)
    emit("toggleSelect", event);
}

function onPlayClick() {
  if (isCurrent.value) {
    player.toggle();
    return;
  }
  emit("play");
}

const router = useRouter();
const player = usePlayerStore();
const library = useLibraryStore();

const primaryArtistId = computed(() => props.track.artists?.[0]?.id ?? null);
const isAi = computed(() => isAiArtist(primaryArtistId.value));
watch(
  primaryArtistId,
  (id) => {
    if (id) ensureAiArtists([id]);
  },
  { immediate: true },
);

const isCurrent = computed(() => player.current?.id === props.track.id);
const isLiked = computed(() => library.liked(props.track.id));
const isDisliked = computed(() => library.disliked(props.track.id));
const reorderable = computed(
  () => props.playlistKind !== null && props.playlistKind !== undefined,
);

function openAlbum(id: string) {
  if (id) void router.push(`/album/${id}`);
}
</script>
