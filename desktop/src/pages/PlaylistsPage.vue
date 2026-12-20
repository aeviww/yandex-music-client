<template>
  <q-page class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden">
    <q-scroll-area class="flex-auto min-h-0" :content-style="{ width: '100%' }" :content-active-style="{ width: '100%' }">
      <div class="pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-[46px]">
        <div class="flex items-center flex-nowrap gap-[12px]">
          <div class="text-[length:var(--page-title)] font-semibold tracking-[-0.045em] leading-[1.12]">Коллекция</div>
          <div class="min-w-0 flex-1" />
          <button class="inline-flex h-8 items-center justify-center px-4 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-200 ease-out hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" type="button" @click="createPlaylist">
            <Icon name="ph:plus" :size="15" />
            <span>Новый плейлист</span>
          </button>
        </div>

        <div class="mt-6 flex flex-wrap items-center gap-3 border-b border-[var(--line)] pb-3">
          <nav class="flex items-center gap-1" aria-label="Раздел коллекции">
            <button v-for="tab in tabs" :key="tab.key" :aria-pressed="view === tab.key"
              class="rounded-[var(--radius-control)] px-3 py-2 text-[13px] font-medium"
              :class="view === tab.key ? 'bg-[var(--surface-2)] text-[color:var(--fg)]' : 'text-[color:var(--fg-dim)] hover:bg-[var(--hover)]'"
              @click="view = tab.key; filter = ''">{{ tab.title }}</button>
            <button class="flex items-center gap-1 rounded-lg px-3 py-2 text-[13px] hover:bg-[var(--hover)]">
              Оценки <Icon name="ph:caret-down" :size="12" />
              <q-menu class="p-2">
                <div v-for="group in ratings" :key="group.name" class="mb-1">
                  <div class="px-3 pb-1 pt-2 text-xs text-[color:var(--fg-dim)]">{{ group.name }}</div>
                  <router-link v-for="(path, i) in group.paths" :key="path" v-close-popup
                    class="block rounded-md px-3 py-2 hover:bg-[var(--hover)]" :to="path">
                    {{ ['Треки', 'Альбомы', 'Артисты'][i] }}
                  </router-link>
                </div>
              </q-menu>
            </button>
          </nav>
          <label class="ml-auto flex h-9 w-56 max-w-full items-center gap-2 rounded-[var(--radius-control)] bg-[var(--surface)] px-3 focus-within:ring-1 focus-within:ring-[var(--accent)]">
            <Icon name="ph:magnifying-glass" :size="16" />
            <input v-model="filter" type="search" :placeholder="view === 'albums' ? 'Найти альбом' : 'Найти плейлист'"
              aria-label="Поиск в коллекции" class="min-w-0 flex-1 !border-0 !bg-transparent !p-0 text-[13px] !outline-none" />
          </label>
        </div>
        <DeviceQueues v-if="syncQueue" />
        <p v-if="filter && !ordered.length && !likedAlbums.length" class="mt-5">Ничего не найдено</p>
        <div v-if="loading" class="mt-10">
          <q-spinner size="24px" color="primary" />
        </div>

        <div v-else class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)] mt-6">
          <div v-for="pl in ordered" :key="pl.kind">
            <div
              class="group/card min-w-0 w-full rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
              @click="router.push(`/playlists/${pl.kind}`)"
            >
              <div
                class="!rounded-[var(--art-radius)] relative rounded-[var(--radius-item)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block w-[100%] aspect-square"
              >
                <img
                  loading="lazy"
                  decoding="async"
                  v-if="pl.cover_url"
                  :src="pl.cover_url"
                />
                <Icon v-else name="ph:playlist" :size="26" class="text-[color:var(--fg-faint)]" />
                <button
                  class="absolute right-[8px] bottom-[8px] flex w-[40px] h-[40px] items-center justify-center p-0 border-0 rounded-full bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer opacity-0 translate-y-[6px] transition-[opacity,transform,background] duration-[160ms,300ms,150ms] ease-[ease,cubic-bezier(0.34,1.56,0.64,1),ease] hover:bg-[color-mix(in_srgb,var(--accent)_88%,white)] active:scale-[0.88] group-hover/card:opacity-100 group-hover/card:translate-y-0"
                  type="button"
                  title="Слушать плейлист"
                  @click.stop="playPlaylist(pl)"
                >
                  <Icon name="ph:play-fill" :size="18" />
                </button>
              </div>
              <div class="flex items-center flex-nowrap mt-2 gap-[6px]">
                <div v-copyable class="min-w-0 flex-1 text-[calc(13px*var(--text-scale,1))] font-medium truncate">{{ pl.title }}</div>
                <div
                  class="flex w-[22px] h-[22px] flex-none items-center justify-center rounded-[calc(var(--radius)*0.5)] text-[color:var(--fg-faint)] cursor-pointer select-none opacity-0 transition-opacity duration-200 ease-out hover:bg-[var(--hover)] hover:text-[color:var(--fg)] group-hover/card:opacity-100 p-0 border-0 appearance-none"
                  :class="{ '!opacity-[1] !bg-transparent !text-[color:var(--accent)] hover:!bg-[var(--hover)] hover:!text-[color:var(--accent)]': library.isPinned(pl.kind) }"
                  @click.stop="library.togglePin(pl.kind)"
                >
                  <Icon
                    :name="library.isPinned(pl.kind) ? 'ph:push-pin-slash' : 'ph:push-pin'"
                    :size="14"
                  />
                  <q-tooltip>{{
                    library.isPinned(pl.kind) ? "Открепить" : "Закрепить"
                  }}</q-tooltip>
                </div>
              </div>
              <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]">
                {{ plural(pl.track_count, "трек", "трека", "треков") }}
              </div>

              <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" context-menu touch-position class="!bg-[var(--surface-2)] !border !border-[color:var(--line)] !rounded-[var(--radius)] shadow-[var(--elev-1)] overflow-x-hidden max-w-[268px]">
                <div class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[196px]">
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="library.togglePin(pl.kind)"
                  >
                    <Icon
                      :name="library.isPinned(pl.kind) ? 'ph:push-pin-slash' : 'ph:push-pin'"
                      :size="17"
                    />
                    <span>{{
                      library.isPinned(pl.kind) ? "Открепить" : "Закрепить"
                    }}</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="router.push(`/playlists/${pl.kind}`)"
                  >
                    <Icon name="ph:playlist" :size="17" />
                    <span>Открыть плейлист</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="playPlaylistWave(pl)"
                  >
                    <Icon name="ph:waves" :size="17" />
                    <span>Волна по плейлисту</span>
                  </div>
                  <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />
                  <div class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis" v-close-popup @click="rename(pl)">                    <Icon name="ph:pencil" :size="17" />
                    <span>Переименовать</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="copyPlaylistLink(pl)"
                  >
                    <Icon name="ph:share-network" :size="17" />
                    <span>Скопировать ссылку</span>
                  </div>
                  <div class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis" v-close-popup @click="share(pl, true)">
                    <Icon name="ph:share-network" :size="17" />
                    <span>Сделать публичным</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="share(pl, false)"
                  >
                    <Icon name="ph:users-three" :size="17" />
                    <span>Сделать личным</span>
                  </div>
                  <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="library.toggleHidden(pl.kind)"
                  >
                    <Icon
                      :name="library.isHidden(pl.kind) ? 'ph:eye' : 'ph:eye-slash'"
                      :size="17"
                    />
                    <span>{{
                      library.isHidden(pl.kind)
                        ? "Вернуть в коллекцию"
                        : "Скрыть плейлист"
                    }}</span>
                  </div>
                  <div class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis" v-close-popup @click="clearTracks(pl)">
                    <Icon name="ph:funnel-simple" :size="17" />
                    <span>Очистить треки</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:#f87171] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:#f87171] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="removePlaylist(pl)"
                  >
                    <Icon name="ph:trash" :size="17" />
                    <span>Удалить плейлист</span>
                  </div>
                </div>
              </q-menu>
            </div>
          </div>

          <div
            v-for="al in likedAlbums"
            :key="`album-${al.id}`"
            class="flex-none"
          >
            <div
              class="rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] hover:bg-[var(--surface)] w-full min-w-0"
              @click="router.push(`/album/${al.id}`)"
            >
              <div class="!rounded-[var(--art-radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block rounded-[var(--radius-item)] w-[100%] aspect-square">
                <img
                  loading="lazy"
                  decoding="async"
                  v-if="al.cover_url"
                  :src="al.cover_url"
                />
                <Icon v-else name="ph:images" :size="26" class="text-[color:var(--fg-faint)]" />
                <div class="absolute left-[8px] bottom-[8px] px-[8px] py-[2px] rounded-full bg-[color-mix(in_srgb,var(--accent)_88%,black)] text-[color:#fff] font-semibold tracking-[0.02em] text-[calc(11px*var(--text-scale,1))]">Альбом</div>
              </div>
              <div class="flex items-center flex-nowrap mt-2 gap-[6px]">
                <div v-copyable class="min-w-0 flex-1 text-[calc(13px*var(--text-scale,1))] font-medium truncate">{{ al.title }}</div>
                <div
                  class="flex-none flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[22px] h-[22px] rounded-[calc(var(--radius)*0.5)]"
                  @click.stop="library.removeAlbumLike(al.id)"
                >
                  <Icon name="ph:heart-fill" :size="14" />
                  <q-tooltip>Убрать из коллекции</q-tooltip>
                </div>
              </div>
              <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">{{ al.artists }}</div>

              <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" context-menu touch-position class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]">
                <div class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[196px]">
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="router.push(`/album/${al.id}`)"
                  >
                    <Icon name="ph:images" :size="17" />
                    <span>Открыть альбом</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="copyAlbumLink(al.id)"
                  >
                    <Icon name="ph:share-network" :size="17" />
                    <span>Скопировать ссылку</span>
                  </div>
                  <div
                    class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:#f87171] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:#f87171] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                    v-close-popup
                    @click="library.removeAlbumLike(al.id)"
                  >
                    <Icon name="ph:heart-break" :size="17" />
                    <span>Убрать из коллекции</span>
                  </div>
                </div>
              </q-menu>
            </div>
          </div>

          <div
            v-if="!filter && !ordered.length && !likedAlbums.length"
            class="p-4 text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]"
          >
            {{ view === "albums" ? "Пока нет сохранённых альбомов" : "Плейлистов нет" }}
          </div>
        </div>

        <template v-if="view === 'playlists' && !filter && hiddenOrdered.length">
          <div class="flex items-center flex-nowrap mt-10">
            <div class="min-w-0 flex-1 text-[length:var(--section-title)] font-semibold tracking-[-0.035em]">Скрытые</div>
            <button type="button" class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none" @click="showHidden = !showHidden">
              {{
                showHidden ? "Свернуть" : `Показать (${hiddenOrdered.length})`
              }}
            </button>
          </div>

          <q-slide-transition>
            <div v-if="showHidden" class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)] mt-2">
              <div
                v-for="pl in hiddenOrdered"
                :key="`hidden-${pl.kind}`"
                class="flex-none"
              >
                <div class="opacity-60 hover:opacity-100 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] hover:bg-[var(--surface)] w-full min-w-0">
                  <div
                    class="!rounded-[var(--art-radius)] relative overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block rounded-[var(--radius-item)]"
                    @click="router.push(`/playlists/${pl.kind}`)"
                  >
                    <img
                      v-if="pl.cover_url"
                      :src="pl.cover_url"
                      loading="lazy"
                      decoding="async"
                    />
                    <Icon v-else name="ph:playlist" :size="26" class="text-[color:var(--fg-faint)]" />
                  </div>

                  <div class="flex items-center flex-nowrap mt-2">
                    <div v-copyable class="min-w-0 flex-1 text-[calc(13px*var(--text-scale,1))] font-medium truncate">{{ pl.title }}</div>
                    <button
                      type="button"
                      class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[22px] h-[22px] flex-none rounded-[calc(var(--radius)*0.5)]"
                      title="Вернуть в коллекцию"
                      @click="library.toggleHidden(pl.kind)"
                    >
                      <Icon name="ph:eye" :size="15" />
                    </button>
                  </div>
                  <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]">
                    {{ plural(pl.track_count, "трек", "трека", "треков") }}
                  </div>

                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180" context-menu touch-position class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]">
                    <div class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[196px]">
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="library.toggleHidden(pl.kind)"
                      >
                        <Icon name="ph:eye" :size="17" />
                        <span>Вернуть в коллекцию</span>
                      </div>
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="router.push(`/playlists/${pl.kind}`)"
                      >
                        <Icon name="ph:playlist" :size="17" />
                        <span>Открыть плейлист</span>
                      </div>
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="playPlaylistWave(pl)"
                      >
                        <Icon name="ph:waves" :size="17" />
                        <span>Волна по плейлисту</span>
                      </div>
                      <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />                    <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:#f87171] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:#f87171] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="removePlaylist(pl)"
                      >
                        <Icon name="ph:trash" :size="17" />
                        <span>Удалить плейлист</span>
                      </div>
                    </div>
                  </q-menu>
                </div>
              </div>
            </div>
          </q-slide-transition>
        </template>
      </div>
    </q-scroll-area>
  </q-page>
</template>

<script setup lang="ts">
import { syncQueue } from "@/lib/syncSettings";
import DeviceQueues from "@/components/DeviceQueues.vue";
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { api } from "@/api/client";
import type { Playlist, Track } from "@/api/types";
import { plural } from "@/lib/format";
import { readCache, swr, writeCache } from "@/lib/cache";
import { askConfirm, askText } from "@/lib/dialogs";
import { copyText } from "@/lib/clipboard";
import { vCopyable } from "@/lib/copyable";
import { albumUrl, playlistUrl } from "@/lib/links";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

const router = useRouter();
const library = useLibraryStore();
const player = usePlayerStore();
const playlists = ref<Playlist[]>([]);
const loading = ref(false);

const tabs = [
  { key: "playlists", title: "Плейлисты" },
  { key: "albums", title: "Альбомы" },
] as const;
const view = ref<"playlists" | "albums">("playlists");
const ratings = [
  { name: "Мне нравится", paths: ["/liked", "/favorites/albums", "/favorites/artists"] },
  { name: "Не нравится", paths: ["/disliked/tracks", "/disliked/albums", "/disliked/artists"] },
];
const filter = ref("");
function matches(item: { title: string }) {
  return item.title.toLowerCase().includes(filter.value.trim().toLowerCase());
}
const likedAlbums = computed(() => view.value === "albums" ? library.sortedLikedAlbums.filter(matches) : []);

const showHidden = ref(false);

const sorted = computed(() => {
  const rank = (kind: number) => {
    const at = library.pinned.indexOf(Number(kind));
    return at === -1 ? library.pinned.length + 1 : at;
  };
  return [...playlists.value].sort((a, b) => rank(a.kind) - rank(b.kind));
});

const ordered = computed(() =>
  view.value === "playlists" ? sorted.value.filter((pl) => !library.isHidden(pl.kind) && matches(pl)) : [],
);

const hiddenOrdered = computed(() =>
  sorted.value.filter((pl) => library.isHidden(pl.kind)),
);

function syncFromStore() {
  playlists.value = [...library.playlists];
  writeCache("home.playlists", playlists.value);
}

function playPlaylistWave(pl: Playlist) {
  void player.waveByPlaylist({
    kind: pl.kind,
    title: pl.title,
    owner_uid: pl.owner_uid ?? null,
  });
  void router.push("/wave");
}

async function playPlaylist(pl: Playlist) {
  const key = `playlist.${pl.kind}`;
  let list = readCache<Track[]>(key) ?? [];
  if (!list.length) {
    list = await api.playlistTracks(pl.kind).catch(() => [] as Track[]);
    if (list.length) writeCache(key, list);
  }
  if (!list.length) return;
  void player.playQueue(list, 0);
}

async function createPlaylist() {
  const title = await askText({
    title: "Новый плейлист",
    placeholder: "Название плейлиста",
    okLabel: "Создать",
  });
  if (!title) return;
  const created = await library.createPlaylist(title);
  if (created) syncFromStore();
}

async function rename(pl: Playlist) {
  const title = await askText({
    title: "Переименовать",
    value: pl.title,
    placeholder: "Название плейлиста",
  });
  if (!title || title === pl.title) return;
  if (await library.renamePlaylist(pl.kind, title)) {
    pl.title = title;
    syncFromStore();
  }
}

function share(pl: Playlist, isPublic: boolean) {
  void library.setPlaylistPublic(pl.kind, isPublic);
}

function copyPlaylistLink(pl: Playlist) {
  void copyText(
    playlistUrl(pl.kind, pl.owner_uid),
    "Ссылка на плейлист скопирована",
  );
}

function copyAlbumLink(id: string | number) {
  void copyText(albumUrl(id), "Ссылка на альбом скопирована");
}

async function clearTracks(pl: Playlist) {
  const ok = await askConfirm({
    title: "Очистить плейлист?",
    message: `Из «${pl.title}» будут убраны все треки.`,
    okLabel: "Очистить",
    danger: true,
  });
  if (!ok) return;
  if (await library.clearPlaylist(pl.kind)) {
    pl.track_count = 0;
    syncFromStore();
  }
}

async function removePlaylist(pl: Playlist) {
  const ok = await askConfirm({
    title: "Удалить плейлист?",
    message: `«${pl.title}» будет удалён безвозвратно.`,
    okLabel: "Удалить",
    danger: true,
  });
  if (!ok) return;
  if (await library.deletePlaylist(pl.kind)) {
    playlists.value = playlists.value.filter((item) => item.kind !== pl.kind);
    writeCache("home.playlists", playlists.value);
  }
}

onMounted(() => {
  playlists.value = readCache<Playlist[]>("home.playlists") ?? [];
  loading.value = !playlists.value.length;

  void swr<Playlist[]>("home.playlists", () => api.playlists(), {
    onData: (data) => {
      playlists.value = data;
      library.playlists = data;
    },
    onSettled: () => {
      loading.value = false;
    },
  });
});
</script>
