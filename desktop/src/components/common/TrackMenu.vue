<template>
  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
    class="select-none overflow-x-hidden max-w-[268px] bg-[var(--surface-2)] rounded-[var(--radius)]"
    max-height="min(76vh, 640px)"
    @before-show="prepareMenu"
    :context-menu="contextMenu"
    :touch-position="contextMenu"
    :anchor="contextMenu ? undefined : 'bottom right'"
    :self="contextMenu ? undefined : 'top right'"
  >
    <div
      class="p-1 min-w-[178px] max-w-[260px] overflow-x-hidden select-none"
    >
      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="library.toggleLike(track)"
      >
        <Icon :name="isLiked ? 'mingcute:heart-fill' : 'mingcute:heart-line'" :size="18" />
        <span>{{ isLiked ? "Убрать из «Мне нравится»" : "Нравится" }}</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="player.waveByTrack(track)"
      >
        <Icon name="mingcute:wave-line" :size="18" />
        <span>Моя волна по треку</span>
      </div>

      <div
        v-if="track.artists && track.artists.length > 0 && track.artists[0]?.id"
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="playArtistWave"
      >
        <Icon name="mingcute:wave-line" :size="18" />
        <span>Волна по артисту ({{ track.artists[0]?.name }})</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="playSimilar"
      >        <Icon name="mingcute:route-line" :size="18" />
        <span>Похожие треки</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="download"
      >
        <Icon name="mingcute:download-2-line" :size="18" />
        <span>Скачать</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="share"
      >
        <Icon name="mingcute:share-2-line" :size="18" />
        <span>Поделиться</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="player.playNext(track)"
      >
        <Icon name="mingcute:playlist-line" :size="18" />
        <span>Играть следующим</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="player.enqueue(track)"
      >
        <Icon name="mingcute:add-circle-line" :size="18" />
        <span>Добавить в конец очереди</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="library.dislike(track)"
      >
        <Icon name="mingcute:heart-crack-line" :size="18" />
        <span>Не нравится</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
      >
        <Icon name="mingcute:classify-add-line" :size="18" />
        <span class="min-w-0 flex-1">Добавить в плейлист</span>
        <Icon name="mingcute:right-line" :size="15" />
        <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
          anchor="top end"
          self="top start"
          class="select-none overflow-x-hidden max-w-[268px] bg-[var(--surface-2)] rounded-[var(--radius)]"
          @show="library.loadMembership()"
        >
          <div
            class="p-[4px] min-w-[178px] max-w-[260px] overflow-x-hidden select-none max-h-[320px] overflow-y-auto"
          >
            <div
              v-for="pl in library.playlists"
              :key="pl.kind"
              class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
              :class="{ picked: library.inPlaylist(pl.kind, track.id), '[&>span]:text-[color:var(--fg)] [&>span]:font-semibold': library.inPlaylist(pl.kind, track.id) }"
              v-close-popup
              @click="library.togglePlaylistTrack(pl.kind, track)"
            >
              <div
                class="!rounded-[var(--art-radius)] w-[26px] h-[26px] rounded-[calc(var(--radius)*0.5)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:block [&_img]:w-full [&_img]:h-full [&_img]:object-cover"
              >
                <img
                  v-if="pl.cover_url"
                  :src="pl.cover_url"
                  loading="lazy"
                  decoding="async"
                />
                <Icon
                  v-else
                  name="mingcute:playlist-2-line"
                  :size="14"
                  class="text-[color:var(--fg-faint)]"
                />
              </div>
              <span class="truncate min-w-0 flex-1">{{ pl.title }}</span>
              <Icon
                v-if="library.inPlaylist(pl.kind, track.id)"
                name="mingcute:check-line"
                :size="16"
                class="text-[color:var(--accent)]"
              />
            </div>
            <div
              v-if="library.membershipLoading"
              class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] px-2 pb-1"
            >
              сверяю плейлисты…
            </div>
            <div
              v-if="!library.playlists.length"
              class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))] p-2"
            >
              Нет плейлистов
            </div>
          </div>
        </q-menu>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="showLyrics"
      >
        <Icon name="mingcute:subtitle-line" :size="18" />
        <span>Показать текст песни</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="showTrailer"
      >
        <Icon name="mingcute:video-line" :size="18" />
        <span>Трейлер</span>
      </div>

      <div
        v-if="track.album_id"
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="goAlbum"
      >
        <Icon name="mingcute:album-line" :size="18" />
        <span>Перейти к альбому</span>
      </div>

      <div
        v-if="track.artists.length === 1"
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="goArtist(track.artists[0]?.id)"
      >
        <Icon name="mingcute:mic-line" :size="18" />
        <span>Перейти к исполнителю</span>
      </div>

      <div
        v-else-if="track.artists.length > 1"
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
      >
        <Icon name="mingcute:mic-line" :size="18" />
        <span class="min-w-0 flex-1">Перейти к исполнителям</span>
        <Icon name="mingcute:right-line" :size="15" />
        <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
          anchor="top end"
          self="top start"
          class="select-none overflow-x-hidden max-w-[268px] bg-[var(--surface-2)] rounded-[var(--radius)]"
        >
          <div
            class="p-1 min-w-[178px] max-w-[260px] overflow-x-hidden select-none"
          >
            <div
              v-for="a in track.artists"
              :key="a.id"
              class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
              v-close-popup
              @click="goArtist(a.id)"
            >
              <span class="truncate">{{ a.name }}</span>
            </div>
          </div>
        </q-menu>
      </div>

      <template v-if="playlistKind !== null && playlistKind !== undefined">
        <div class="h-[1px] bg-[var(--line)] mx-1 my-1.5" />
        <div
          class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[#f87171] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[#f87171] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
          v-close-popup
          @click="emit('remove')"
        >
          <Icon name="mingcute:delete-2-line" :size="18" />
          <span>Удалить из плейлиста</span>
        </div>
      </template>

      <div class="h-[1px] bg-[var(--line)] mx-1 my-1.5" />

      <div
        v-if="cleanAvailable"
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="toggleCensorVersion"
      >
        <Icon :name="playsOriginal ? 'mingcute:heart-crack-line' : 'gravity-ui:logo-yandex'" :size="18" />
        <span>{{
          playsOriginal
            ? "Играть версию без цензуры"
            : "Играть версию с Яндекс Музыки"
        }}</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="openReplace"
      >
        <Icon name="mingcute:upload-2-line" :size="18" />
        <span>{{
          hasReplacement ? "Своя версия — настроить" : "Подменить версию"
        }}</span>
      </div>

      <div
        class="flex items-center gap-[8px] h-[30px] px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
        v-close-popup
        @click="openInfo"
      >
        <Icon name="mingcute:information-line" :size="18" />
        <span>О треке</span>
      </div>
    </div>
  </q-menu>

  <q-dialog v-if="replaceOpenMounted" transition-show="fade" transition-hide="fade" :transition-duration="220" v-model="replaceOpen" @hide="replaceOpenMounted = false">
    <div
      class="bg-[var(--surface)] border border-solid border-[color:var(--line)] rounded-[var(--radius)] pt-[22px] px-[24px] pb-[26px] w-[430px] max-w-[92vw]"
    >
      <div class="flex flex-wrap items-start flex-nowrap gap-[12px]">
        <div class="min-w-0 flex-1 min-w-[0]">
          <span class="text-[20px] font-bold tracking-[-0.01em] truncate"
            >Своя версия трека</span
          >
          <div
            class="text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] truncate"
          >
            {{ track.title }}
          </div>
        </div>
        <div
          class="flex w-[30px] h-[30px] items-center justify-center rounded-full text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
          v-close-popup
        >
          <Icon name="mingcute:close-line" :size="16" />
        </div>
      </div>

      <p
        class="text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] pt-4 leading-[1.45]"
      >
        Вставь прямую ссылку на аудиофайл или путь на диске — именно он будет
        играть вместо этого трека. Подмена сохранится и переживёт перезапуск.
      </p>

      <div
        class="flex items-center gap-[8px] h-[36px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface)] border border-solid border-transparent transition-[border-color,background] duration-200 ease-out focus-within:border-[color:var(--accent)] focus-within:bg-[var(--surface-2)] [&_input]:flex-1 [&_input]:min-w-0 [&_input]:bg-transparent [&_input]:outline-none [&_input]:text-[color:var(--fg)] [&_input]:text-[13px] [&_input]:border-0 [&_input::placeholder]:text-[color:var(--fg-faint)] mt-4 [&_select]:w-full [&_select]:border-0 [&_select]:bg-transparent [&_select]:outline-none [&_select]:text-[color:var(--fg)] [&_select]:text-[13px] [&_select]:cursor-pointer"
      >
        <input
          v-model="replaceSource"
          type="text"
          spellcheck="false"
          placeholder="https://…/track.mp3 или C:\Music\track.flac"
        />
      </div>

      <div
        class="flex items-center gap-[8px] h-[36px] px-[12px] py-0 rounded-[var(--radius-item)] bg-[var(--surface)] border border-solid border-transparent transition-[border-color,background] duration-200 ease-out focus-within:border-[color:var(--accent)] focus-within:bg-[var(--surface-2)] [&_input]:flex-1 [&_input]:min-w-0 [&_input]:bg-transparent [&_input]:outline-none [&_input]:text-[color:var(--fg)] [&_input]:text-[13px] [&_input]:border-0 [&_input::placeholder]:text-[color:var(--fg-faint)] mt-2 [&_select]:w-full [&_select]:border-0 [&_select]:bg-transparent [&_select]:outline-none [&_select]:text-[color:var(--fg)] [&_select]:text-[13px] [&_select]:cursor-pointer"
      >
        <input
          v-model="replaceLabel"
          type="text"
          spellcheck="false"
          placeholder="Подпись: например, «без цензуры»"
        />
      </div>

      <div class="flex flex-wrap items-center mt-4 gap-[8px]">
        <button
          class="inline-flex h-9 items-center justify-center px-5 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-200 ease-out hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
          type="button"
          @click="saveReplace"
        >
          Сохранить
        </button>
        <button
          v-if="hasReplacement"
          class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-[background,border-color,color] duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
          type="button"
          @click="dropReplace"
        >
          Убрать подмену
        </button>
      </div>
    </div>
  </q-dialog>

  <q-dialog v-if="infoMounted" transition-show="fade" transition-hide="fade" :transition-duration="220" v-model="info" @hide="closeInfo">
    <div
      class="bg-[var(--surface)] border border-solid border-[color:var(--line)] rounded-[var(--radius)] pt-[22px] px-[24px] pb-[26px] w-[430px] max-w-[92vw]"
    >
      <div class="flex flex-wrap items-start flex-nowrap gap-[12px]">
        <div
          class="min-w-0 flex-1 flex items-center flex-nowrap gap-[7px] min-w-[0]"
        >
          <span class="text-[20px] font-bold tracking-[-0.01em] truncate">{{
            details?.title || track.title
          }}</span>
          <Icon
            v-if="details?.explicit"
            name="mingcute:information-line"
            :size="16"
            class="text-[color:var(--fg-faint)]"
          />
        </div>
        <div
          class="flex w-[30px] h-[30px] items-center justify-center rounded-full text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] p-0 border-0 appearance-none"
          v-close-popup
        >
          <Icon name="mingcute:close-line" :size="16" />
        </div>
      </div>

      <div v-if="loading" class="flex flex-wrap justify-center py-10">
        <q-spinner size="22px" color="grey-6" />
      </div>

      <div
        v-else-if="error"
        class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))] pt-6"
      >
        {{ error }}
      </div>

      <div v-else class="flex flex-col gap-[16px] mt-[24px]">
        <div v-for="row in rows" :key="row.label">
          <div class="text-[13px] font-semibold">{{ row.label }}</div>
          <div class="text-[13px] text-[color:var(--fg-dim)] mt-[3px] break-words">
            {{ row.value }}
          </div>
        </div>
      </div>
    </div>
  </q-dialog>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { Notify } from "quasar";
import { useRouter } from "vue-router";
import { api } from "@/api/client";
import type { Track, TrackInfo } from "@/api/types";
import { openTrackLyrics } from "@/lib/dialogs";
import { copyText } from "@/lib/clipboard";
import { trackUrl } from "@/lib/links";
import { artistNames, formatDuration } from "@/lib/format";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";
import { clearOverride, getOverride, setOverride } from "@/lib/censorOverrides";
import { openTrailerDialog } from "@/lib/dialogs";
import { ensureCensorList, isCensored, prefersOriginal } from "@/lib/censor";
import { useUiStore } from "@/stores/ui/index";
import {
  openShareDialog,
  readShareConfig,
  readShareMode,
  shareTrackToServer,
} from "@/lib/share";

const props = withDefaults(
  defineProps<{
    track: Track;
    playlistKind?: number | string | null;
    contextMenu?: boolean;
  }>(),
  { playlistKind: null, contextMenu: false },
);
const emit = defineEmits<{ remove: [] }>();

defineOptions({ inheritAttrs: false });

const contextMenu = computed(() => props.contextMenu);

const router = useRouter();
const library = useLibraryStore();
const player = usePlayerStore();
const infoMounted = ref(false);
const info = ref(false);
const loading = ref(false);
const error = ref("");
const details = ref<TrackInfo | null>(null);

function formatReleaseDate(value: string | null | undefined): string {
  if (!value) return "";
  const raw = value.trim();
  if (!raw) return "";
  const parsed = new Date(raw);
  if (Number.isNaN(parsed.getTime())) {
    const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(raw);
    return match ? `${match[3]}.${match[2]}.${match[1]}` : raw;
  }
  const hasTime = /\d{2}:\d{2}/.test(raw);
  const date = parsed.toLocaleDateString("ru-RU", {
    day: "numeric",
    month: "long",
    year: "numeric",
  });
  if (!hasTime) return date;
  const time = parsed.toLocaleTimeString("ru-RU", {
    hour: "2-digit",
    minute: "2-digit",
  });
  return `${date}, ${time}`;
}

const rows = computed(() => {
  const d = details.value;
  const list: Array<{ label: string; value: string }> = [];
  if (!d) return list;
  if (d.version) list.push({ label: "Версия", value: d.version });
  if (d.label) list.push({ label: "Лейбл", value: d.label });
  if (d.artists.length)
    list.push({ label: "Исполнитель", value: d.artists.join(", ") });
  if (d.composers.length)
    list.push({ label: "Автор музыки", value: d.composers.join(", ") });
  if (d.lyricists.length)
    list.push({ label: "Автор текста", value: d.lyricists.join(", ") });
  if (d.source) list.push({ label: "Источник фонограммы", value: d.source });
  if (d.album) list.push({ label: "Альбом", value: d.album });
  const release = formatReleaseDate(d.release_date);
  if (release) list.push({ label: "Дата выхода", value: release });
  else if (d.year) list.push({ label: "Год", value: String(d.year) });
  if (d.duration_ms)
    list.push({ label: "Длительность", value: formatDuration(d.duration_ms) });
  return list;
});

function playArtistWave() {
  const artist = props.track.artists?.[0];
  if (!artist?.id) return;
  void player.waveByArtist({ id: artist.id, name: artist.name });
}

async function playSimilar() {
  try {
    const list = await api.similarTracks(props.track.id);
    if (!list.length) {
      Notify.create({ message: "Похожих треков не нашлось" });
      return;
    }
    await player.playQueue(list, 0);
    Notify.create({ message: `Похожих треков: ${list.length}` });
  } catch {
    Notify.create({ message: "Не удалось загрузить похожие треки" });
  }
}

function closeInfo() {
  infoMounted.value = false;
  details.value = null;
}

async function openInfo() {
  infoMounted.value = true;
  info.value = true;
  error.value = "";
  loading.value = true;
  try {
    details.value = await api.trackInfo(props.track.id);
    if (!rows.value.length)
      error.value = "Яндекс не отдал информацию о этом треке";
  } catch (e) {
    error.value =
      e instanceof Error ? e.message : "Не удалось загрузить информацию";
  } finally {
    loading.value = false;
  }
}

const track = computed(() => props.track);
const playlistKind = computed(() => props.playlistKind);
const isLiked = computed(() => library.liked(props.track.id));

const replaceOpenMounted = ref(false);
const replaceOpen = ref(false);
const replaceSource = ref("");
const replaceLabel = ref("");
const replaceSaved = ref(0);

const ui = useUiStore();
const censorTick = ref(0);

const cleanAvailable = computed(() => {
  void censorTick.value;
  return ui.settings.censorBypass && isCensored(props.track.id);
});

const playsOriginal = computed(() => {
  void censorTick.value;
  return prefersOriginal(props.track.id);
});

async function toggleCensorVersion() {
  const next = !playsOriginal.value;
  await player.useOriginalVersion(props.track.id, next);
  censorTick.value += 1;
  Notify.create({
    message: next
      ? "Играет версия с Яндекс Музыки"
      : "Играет версия без цензуры",
  });
}

const hasReplacement = computed(() => {
  void replaceSaved.value;
  return Boolean(getOverride(props.track.id));
});

function openReplace() {
  const saved = getOverride(props.track.id);
  replaceSource.value = saved?.source ?? "";
  replaceLabel.value = saved?.label ?? "без цензуры";
  replaceOpenMounted.value = true;
  replaceOpen.value = true;
}

function saveReplace() {
  const source = replaceSource.value.trim();
  if (!source) {
    Notify.create({
      type: "negative",
      message: "Нужна ссылка или путь к файлу",
    });
    return;
  }
  setOverride(props.track.id, source, replaceLabel.value || "своя версия");
  replaceSaved.value += 1;
  replaceOpen.value = false;
  Notify.create({ message: "Подмена сохранена" });
  if (player.current?.id === props.track.id) void player.loadCurrent();
}

function dropReplace() {
  clearOverride(props.track.id);
  replaceSaved.value += 1;
  replaceSource.value = "";
  replaceOpen.value = false;
  Notify.create({ message: "Подмена убрана" });
  if (player.current?.id === props.track.id) void player.loadCurrent();
}

async function download() {
  Notify.create({ message: "Скачивание началось" });
  try {
    const path = await api.download(
      props.track.id,
      `${artistNames(props.track.artists)} - ${props.track.title}`,
    );
    Notify.create({ type: "positive", message: `Сохранил: ${path}` });
  } catch (e) {
    Notify.create({
      type: "negative",
      message: e instanceof Error ? e.message : "Не удалось скачать трек",
    });
  }
}

async function shareAudio() {
  const config = readShareConfig();
  if (!config.server || !config.token) {
    openShareDialog(props.track);
    return;
  }

  const dismiss = Notify.create({
    spinner: true,
    message: "Готовлю ссылку на MP3…",
    timeout: 0,
  });
  try {
    const link = await shareTrackToServer(props.track, config);
    dismiss();
    await copyText(link, "Ссылка на MP3 скопирована");
  } catch (e) {
    dismiss();
    openShareDialog(
      props.track,
      e instanceof Error ? e.message : "Не удалось поделиться треком",
    );
  }
}

async function share() {
  const mode = readShareMode();
  if (mode === "yandex") {
    await copyText(trackUrl(props.track), "Ссылка из Я.Музыки скопирована");
    return;
  }
  if (mode === "mp3") {
    await shareAudio();
    return;
  }
  openShareDialog(props.track);
}

function showLyrics() {
  openTrackLyrics(props.track);
}

function showTrailer() {
  openTrailerDialog({
    kind: "track",
    id: props.track.id,
    heading: "Трейлер трека",
    subtitle: props.track.title,
    cover: props.track.cover_url_large || props.track.cover_url,
    playFull: () => player.playQueue([props.track], 0),
  });
}

function goAlbum() {
  if (props.track.album_id) void router.push(`/album/${props.track.album_id}`);
}

function goArtist(id?: string) {
  if (id) void router.push(`/artist/${id}`);
}

function prepareMenu() {
  if (!library.playlists.length) void library.init();
  if (ui.settings.censorBypass) {
    void ensureCensorList().then(() => {
      censorTick.value += 1;
    });
  }
}
</script>
