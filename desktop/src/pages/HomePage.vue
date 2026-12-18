<template>
  <q-page
    class="h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !overflow-hidden"
  >
    <q-scroll-area class="h-full w-full overscroll-contain">
      <div class="min-w-0">
        <div
          class="mx-auto w-full max-w-[1240px] px-[var(--page-padding,40px)]"
        >
          <header class="flex min-w-0 items-center gap-3 pt-[var(--page-top-gap)]">
            <h1 class="m-0 min-w-0 truncate text-[length:var(--page-title)] font-semibold leading-tight tracking-[-0.03em]">{{ greeting }}</h1>
            <div class="ml-auto flex shrink-0 items-center gap-2">
              <router-link to="/playlists" class="hidden px-2 text-xs !text-[color:var(--fg-dim)] hover:!text-[color:var(--fg)] lg:block">Коллекция</router-link>
              <router-link to="/search" class="hidden px-2 text-xs !text-[color:var(--fg-dim)] hover:!text-[color:var(--fg)] lg:block">Поиск</router-link>
              <button v-if="ui.settings.showHomeEditButton" type="button" class="flex h-8 items-center gap-1.5 rounded-[var(--radius-control)] border-0 bg-[var(--surface)] px-3 text-xs transition-colors hover:bg-[var(--hover)]" :aria-expanded="homeEditMode" @click="ui.toggleHomeEdit()">
                <Icon name="mingcute:edit-2-line" :size="14" />{{ homeEditMode ? "Готово" : "Настроить" }}
              </button>
            </div>
          </header>

          <div v-if="feature || ui.settings.homeWave" class="mt-[var(--space)] grid min-w-0 items-stretch gap-x-[var(--space)] gap-y-3 border-0 border-b border-solid border-[color:var(--line)] pb-[var(--space)] [grid-template-columns:repeat(auto-fit,minmax(min(100%,316px),1fr))]">
            <div v-if="feature" class="flex min-w-0 items-center gap-[var(--space)]">
              <button type="button" class="group relative grid aspect-square w-[min(40%,var(--card-size),19vh)] shrink-0 place-items-center overflow-hidden rounded-[var(--art-radius)] border-0 bg-[var(--surface)] p-0" :aria-label="resumeLabel" @click="resume">
                <img v-if="feature.cover_url" :src="feature.cover_url" alt="" decoding="async" class="absolute inset-0 size-full object-cover" />
                <Icon v-else name="mingcute:music-line" :size="32" />
                <span class="absolute inset-0 grid place-items-center bg-black/40 text-white opacity-0 transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100"><Icon :name="resumeIcon" :size="30" /></span>
              </button>
              <div class="min-w-0">
                <h2 class="m-0 line-clamp-2 break-words text-[clamp(18px,1.6vw,24px)] font-semibold leading-tight tracking-[-0.025em]">{{ feature.title }}</h2>
                <p class="mb-4 mt-1 truncate text-[13px] text-[color:var(--fg-dim)]">{{ feature.subtitle }}</p>
                <button type="button" :disabled="player.loading" class="flex h-8 items-center gap-1.5 rounded-full border-0 bg-[var(--fg)] px-3.5 text-xs font-semibold text-[color:var(--bg)] transition-transform hover:scale-[1.03] active:scale-95 disabled:opacity-60" @click="resume">
                  <Icon :name="resumeIcon" :size="14" />{{ resumeLabel }}
                </button>
              </div>
            </div>
            <div v-if="ui.settings.homeWave" class="relative isolate flex min-h-[clamp(120px,19vh,184px)] min-w-0 items-center justify-center">
              <WaveBackdrop :artwork="player.current?.cover_url || feature?.cover_url" :playing="player.isPlaying" />
              <button type="button" class="relative flex items-center gap-2 border-0 bg-transparent p-2 text-[clamp(20px,2vw,28px)] font-semibold tracking-[-0.03em] transition-transform duration-200 hover:scale-[1.04] active:scale-95" @click="openWave">
                <Icon :name="player.waveActive && player.isPlaying ? 'mingcute:wave-line' : 'mingcute:play-fill'" :size="24" />Моя волна
              </button>
            </div>
          </div>

          <div
            v-for="sectionId in orderedHomeSections"
            :key="sectionId"
            class="relative"
            :class="[
              homeEditMode
                ? 'rounded-[var(--radius)] outline-dashed outline-1 outline-[color:color-mix(in_srgb,var(--accent)_26%,transparent)] [outline-offset:2px]'
                : '',
              sectionDragId === sectionId ? 'opacity-50' : '',
              sectionOver?.id === sectionId && !sectionOver.after
                ? 'shadow-[inset_0_2px_0_var(--accent)]'
                : '',
              sectionOver?.id === sectionId && sectionOver.after
                ? 'shadow-[inset_0_-2px_0_var(--accent)]'
                : '',
            ]"
            :draggable="homeEditMode"
            @dragstart="startSectionDrag(sectionId, $event)"
            @dragend="endSectionDrag"
            @dragover="onSectionDragOver(sectionId, $event)"
            @dragleave="onSectionDragLeave(sectionId)"
            @drop="onSectionDrop(sectionId, $event)"
          >
          <div
            v-if="homeEditMode"
            class="mt-[26px] flex items-center gap-[8px] rounded-[var(--radius-item)] border border-dashed border-[color:color-mix(in_srgb,var(--accent)_45%,transparent)] bg-[color-mix(in_srgb,var(--surface-2)_72%,transparent)] px-[10px] py-[7px]"
          >
            <Icon
              name="mingcute:dots-line"
              :size="14"
              class="flex-none cursor-grab text-[color:var(--fg-faint)]"
            />
            <span
              class="truncate text-[10.5px] font-semibold uppercase tracking-[0.07em] text-[color:var(--fg-dim)]"
            >
              {{ sectionEditorLabel(sectionId) }}
            </span>
            <span class="ml-auto flex flex-none items-center gap-[1px]">
              <button
                type="button"
                class="grid h-[22px] w-[22px] place-items-center rounded-[calc(var(--radius)*0.5)] border-0 bg-transparent p-0 text-[color:var(--fg-faint)] cursor-pointer transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                title="Переименовать секцию"
                @click.stop="openSectionDialog(sectionId)"
              >
                <Icon name="mingcute:edit-2-line" :size="14" />
              </button>
              <button
                type="button"
                class="grid h-[22px] w-[22px] place-items-center rounded-[calc(var(--radius)*0.5)] border-0 bg-transparent p-0 text-[color:var(--fg-faint)] cursor-pointer transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                title="Скрыть секцию"
                @click.stop="ui.toggleHomeSection(sectionId)"
              >
                <Icon name="mingcute:eye-close-line" :size="14" />
              </button>
            </span>
          </div>

          <template
            v-if="sectionId === 'playlists' && visiblePlaylists.length"
          >
            <HomeShelf v-slot="{ items }" :items="visiblePlaylists" :title="sectionTitle('playlists', 'Плейлисты')" to="/playlists" compact>
              <div
                v-for="pl in items"
                :key="pl.kind"
                class="group relative grid grid-cols-[52px_minmax(0,1fr)] items-center gap-x-3 min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                tabindex="0"
                @keydown.enter.self.prevent="router.push(`/playlists/${pl.kind}`)"
                @click="router.push(`/playlists/${pl.kind}`)"
              >
                <div
                  class="!rounded-[var(--art-radius)] relative row-span-2 aspect-square w-full rounded-[var(--radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block"
                >
                  <img
                    v-if="pl.cover_url"
                    loading="lazy"
                    decoding="async"
                    :src="pl.cover_url"
                  />
                  <Icon
                    v-else
                    name="mingcute:playlist-2-line"
                    :size="24"
                    class="text-[color:var(--fg-dim)]"
                  />

                  <button
                    class="absolute inset-0 grid place-items-center border-0 bg-black/50 text-white opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100"
                    type="button"
                    title="Слушать"
                    @click.stop="playPlaylist(pl)"
                  >
                    <Icon name="mingcute:play-fill" :size="15" />
                  </button>

                  <span
                    v-if="library.isPinned(pl.kind)"
                    class="pointer-events-none absolute left-0 top-0 group-hover:hidden flex h-[24px] w-[24px] items-center justify-center rounded-full bg-black/55 text-[color:var(--fg)]"
                    title="Закреплён в боковой панели"
                  >
                    <Icon name="mingcute:pin-2-line" :size="11" />
                  </span>
                </div>

                <div
                  v-copyable
                  class="self-end text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                >
                  {{ pl.title }}
                </div>
                <div
                  class="self-start text-[12px] leading-[1.45] text-[color:var(--fg-dim)] truncate"
                >
                  {{ plural(pl.track_count, "трек", "трека", "треков") }}
                </div>

                <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                  context-menu
                  touch-position
                  class="!rounded-[var(--radius)] !border !border-[color:var(--line)] !bg-[var(--surface-2)] shadow-[var(--elev-1)] overflow-x-hidden max-w-[268px]"
                >
                  <div
                    class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[216px]"
                  >
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playPlaylist(pl)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Слушать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="router.push(`/playlists/${pl.kind}`)"
                    >
                      <Icon name="mingcute:playlist-2-line" :size="17" />
                      <span>Открыть плейлист</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="library.togglePin(pl.kind)"
                    >
                      <Icon
                        :name="
                          library.isPinned(pl.kind)
                            ? 'gravity-ui:pin-slash'
                            : 'mingcute:pin-2-line'
                        "
                        :size="17"
                      />
                      <span>{{
                        library.isPinned(pl.kind) ? "Открепить" : "Закрепить"
                      }}</span>
                    </div>

                    <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />

                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="rename(pl)"
                    >
                      <Icon name="mingcute:pencil-line" :size="17" />
                      <span>Переименовать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="library.setPlaylistPublic(pl.kind, true)"
                    >
                      <Icon name="mingcute:share-2-line" :size="17" />
                      <span>Сделать публичным</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="library.setPlaylistPublic(pl.kind, false)"
                    >
                      <Icon name="mingcute:user-2-line" :size="17" />
                      <span>Сделать личным</span>
                    </div>

                    <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />

                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:#f87171] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:#f87171] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="removePlaylist(pl)"
                    >
                      <Icon name="mingcute:delete-2-line" :size="17" />
                      <span>Удалить плейлист</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </HomeShelf>
          </template>

          <template v-else-if="sectionId === 'recent'">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('recent', 'недавно прослушанные') }}
              </h2>
              <router-link to="/stats?view=history" class="text-xs !text-[color:var(--fg-dim)] hover:!text-[color:var(--accent)]">Вся история →</router-link>
            </div>

            <div class="grid grid-cols-2 gap-x-[var(--space)] gap-y-1 max-[1100px]:grid-cols-1">
              <template v-if="recent.length">
                <div
                  v-for="r in recent"
                  :key="r.id"
                  class="group relative grid grid-cols-[48px_minmax(0,1fr)] items-center gap-x-3 min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                  tabindex="0"
                  @keydown.enter.self.prevent="openRecent(r)"
                  @click="openRecent(r)"
                >
                  <div
                    class="!rounded-[var(--art-radius)] relative row-span-2 size-12 rounded-[var(--radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block"
                  >
                    <img
                      v-if="r.cover_url"
                      loading="lazy"
                      decoding="async"
                      :src="r.cover_url"
                    />
                    <Icon
                      v-else
                      name="mingcute:album-line"
                      :size="22"
                      class="text-[color:var(--fg-faint)]"
                    />

                    <button
                      class="absolute inset-0 grid place-items-center border-0 bg-black/50 text-white opacity-0 transition-opacity group-hover:opacity-100"
                      type="button"
                      title="Слушать"
                      @click.stop="playRecent(r)"
                    >
                      <Icon name="mingcute:play-fill" :size="15" />
                    </button>
                  </div>
                  <div
                    v-copyable
                    class="self-end text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                  >
                    {{ r.title }}
                  </div>
                  <div
                    class="self-start text-[12px] leading-[1.45] text-[color:var(--fg-faint)] truncate"
                  >
                    {{ r.subtitle }}
                  </div>
                </div>
              </template>

              <template v-else>
                <div
                  class="col-span-full py-[28px] text-[13.5px] text-[color:var(--fg-faint)]"
                >
                  тут появится то, что послушаешь
                </div>
              </template>
            </div>
          </template>

          <template v-else-if="sectionId === 'releases' && releases.length">
            <HomeShelf v-slot="{ items }" :items="releases" :title="sectionTitle('releases', 'Новые релизы')">
              <div
                  v-for="a in items"
                  :key="a.id"
                  class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                  tabindex="0"
                  @keydown.enter.self.prevent="router.push(`/album/${a.id}`)"
                  @click="router.push(`/album/${a.id}`)"
                >
                  <div
                    class="!rounded-[var(--art-radius)] relative aspect-square w-full rounded-[var(--radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block"
                  >
                    <img
                      v-if="a.cover_url"
                      loading="lazy"
                      decoding="async"
                      :src="a.cover_url"
                    />
                    <Icon
                      v-else
                      name="mingcute:album-line"
                      :size="22"
                      class="text-[color:var(--fg-dim)]"
                    />

                    <button
                      :class="fab"
                      type="button"
                      title="Слушать"
                      @click.stop="playAlbum(a.id)"
                    >
                      <Icon name="mingcute:play-fill" :size="15" />
                    </button>
                  </div>
                  <div
                    v-copyable
                    class="mt-[9px] text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                  >
                    {{ a.title }}
                  </div>
                  <div
                    class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-dim)] truncate"
                  >
                    {{ a.artist || a.year || "" }}
                  </div>
                </div>
            </HomeShelf>
          </template>

          <template v-else-if="sectionId === 'picks' && picks.length">
            <HomeShelf v-slot="{ items }" :items="picks" :title="sectionTitle('picks', 'Рекомендации')">
              <div
                v-for="p in items"
                :key="`${p.kind}-${p.id}`"
                class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                tabindex="0"
                @keydown.enter.self.prevent="openPick(p)"
                @click="openPick(p)"
              >
                <div
                  class="relative aspect-square w-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block [background-color:attr(data-tint_type(<color>),var(--surface-2))]"
                  :class="
                    p.kind === 'artist' ? 'rounded-full' : 'rounded-[var(--radius)]'
                  "
                  :data-tint="p.color"
                >
                  <img
                    v-if="p.cover_url"
                    loading="lazy"
                    decoding="async"
                    :src="p.cover_url"
                  />
                  <Icon
                    v-else
                    :name="
                      p.kind === 'artist'
                        ? 'mingcute:user-2-line'
                        : 'mingcute:album-line'
                    "
                    :size="22"
                    class="text-[color:var(--fg-dim)]"
                  />

                  <button
                    :class="fab"
                    type="button"
                    title="Слушать"
                    @click.stop="playPick(p)"
                  >
                    <Icon name="mingcute:play-fill" :size="15" />
                  </button>
                </div>

                <div
                  v-copyable
                  class="mt-[9px] text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                >
                  {{ p.name }}
                </div>
                <div
                  class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-dim)] truncate"
                >
                  {{
                    p.artists.length ? artistNames(p.artists) : p.description
                  }}
                </div>

                <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                  context-menu
                  touch-position
                  class="!rounded-[var(--radius)] !border !border-[color:var(--line)] !bg-[var(--surface-2)] shadow-[var(--elev-1)] overflow-x-hidden max-w-[268px]"
                >
                  <div
                    class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[212px]"
                  >
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playPick(p)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Слушать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="openPick(p)"
                    >
                      <Icon
                        :name="
                          p.kind === 'artist'
                            ? 'mingcute:mic-line'
                            : 'mingcute:album-line'
                        "
                        :size="17"
                      />
                      <span>{{
                        p.kind === "artist"
                          ? "Открыть артиста"
                          : "Открыть альбом"
                      }}</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="waveFrom(p)"
                    >
                      <Icon name="mingcute:wave-line" :size="17" />
                      <span>Волна по этому</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </HomeShelf>
          </template>

          <template v-else-if="sectionId === 'waves' && waves.length">
            <HomeShelf v-slot="{ items }" :items="waves" :title="sectionTitle('waves', 'Миксы')" to="/wave" compact>
              <div
                v-for="w in items"
                :key="w.id"
                class="group relative grid grid-cols-[52px_minmax(0,1fr)] items-center gap-x-3 min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                tabindex="0"
                @keydown.enter.self.prevent="playWave(w)"
                @click="playWave(w)"
              >
                <div
                  class="relative row-span-2 aspect-square w-full rounded-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block [background-color:attr(data-tint_type(<color>),var(--surface-2))]"
                  :data-tint="w.color"
                >
                  <img
                    v-if="w.cover_url"
                    loading="lazy"
                    decoding="async"
                    :src="w.cover_url"
                  />
                  <Icon
                    v-else
                    name="mingcute:wave-line"
                    :size="20"
                    class="text-[color:var(--fg-dim)]"
                  />

                  <span class="absolute inset-0 grid place-items-center border-0 bg-black/50 text-white opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100" title="Запустить">
                    <Icon name="mingcute:play-fill" :size="15" />
                  </span>
                </div>

                <div
                  v-copyable
                  class="self-end text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                >
                  {{ w.name }}
                </div>
                <div
                  class="self-start text-[12px] leading-[1.45] text-[color:var(--fg-dim)] truncate"
                >
                  {{ w.description }}
                </div>

                <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                  context-menu
                  touch-position
                  class="!rounded-[var(--radius)] !border !border-[color:var(--line)] !bg-[var(--surface-2)] shadow-[var(--elev-1)] overflow-x-hidden max-w-[268px]"
                >
                  <div
                    class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[200px]"
                  >
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playWave(w)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Запустить волну</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-dim)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="router.push('/wave')"
                    >
                      <Icon name="mingcute:wave-line" :size="17" />
                      <span>Открыть страницу волны</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </HomeShelf>
          </template>

          <template v-else-if="sectionId === 'concerts' && concerts.length">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <div class="flex items-baseline gap-[10px]">
                <h2
                  class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
                >
                  {{ sectionTitle('concerts', 'концерты для вас') }}
                </h2>
                <span class="text-[12px] text-[color:var(--fg-faint)]">
                  {{ pluralWord(concerts.length, "концерт", "концерта", "концертов") }}
                </span>
              </div>
              <button
                class="inline-flex items-center p-0 border-0 bg-transparent text-[color:var(--fg-faint)] cursor-pointer text-[12px] whitespace-nowrap appearance-none transition-colors hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.6]"
                type="button"
                @click="router.push('/concerts')"
              >
                все концерты
              </button>
            </div>

            <div class="grid grid-cols-4 gap-[14px] max-[1100px]:grid-cols-3 max-[860px]:grid-cols-2 max-[560px]:grid-cols-1">
              <ConcertCard
                v-for="c in concerts.slice(0, 4)"
                :key="c.id"
                :concert="c"
                width="100%"
              />
            </div>
          </template>

          <template v-else-if="sectionId === 'neuro' && neuroItems.length">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('neuro', 'нейромузыка') }}
              </h2>
            </div>

            <div class="relative mt-[16px]">
              <div
                ref="neuroStrip"
                class="grid grid-flow-col auto-cols-[calc((100%_-_36px)/3)] gap-x-[18px] overflow-x-auto scroll-smooth [scrollbar-width:none] [&::-webkit-scrollbar]:hidden max-[720px]:auto-cols-[78%]"
                @scroll.passive="updateNeuroArrows"
              >
                <button
                  v-for="n in neuroItems"
                  :key="n.id"
                  type="button"
                  class="flex h-[60px] min-w-0 cursor-pointer appearance-none items-center justify-center gap-[10px] rounded-[var(--radius-panel)] border-0 bg-[var(--surface-2)] px-[16px] text-[17px] font-bold leading-none tracking-[-0.01em] text-white transition-[filter,transform] duration-200 ease-out hover:brightness-110 active:scale-[0.98] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--fg)] [background-color:attr(data-tint_type(<color>),var(--surface-2))]"
                  :data-tint="n.color"
                  :title="n.title"
                  @click="playNeuro(n)"
                >
                  <Icon
                    :name="
                      neuro.item?.id === n.id && neuro.playing
                        ? 'mingcute:pause-fill'
                        : 'mingcute:play-fill'
                    "
                    :size="16"
                    class="flex-none"
                  />
                  <span v-copyable class="min-w-0 truncate">{{ n.title }}</span>
                </button>
              </div>

              <button
                v-if="neuroCanLeft"
                class="absolute left-[-14px] top-1/2 z-[2] flex h-[36px] w-[36px] -translate-y-1/2 items-center justify-center rounded-full border border-solid border-[color:var(--line)] bg-[var(--surface)] text-[color:var(--fg)] shadow-[0_10px_28px_-14px_rgba(0,0,0,0.8)] cursor-pointer transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)]"
                type="button"
                title="Назад"
                @click="scrollNeuro(-1)"
              >
                <Icon name="mingcute:arrow-left-line" :size="18" />
              </button>

              <button
                v-if="neuroCanRight"
                class="absolute right-[-14px] top-1/2 z-[2] flex h-[36px] w-[36px] -translate-y-1/2 items-center justify-center rounded-full border border-solid border-[color:var(--line)] bg-[var(--surface)] text-[color:var(--fg)] shadow-[0_10px_28px_-14px_rgba(0,0,0,0.8)] cursor-pointer transition-[background,color] duration-200 ease-out hover:bg-[var(--hover)]"
                type="button"
                title="Дальше"
                @click="scrollNeuro(1)"
              >
                <Icon name="mingcute:arrow-right-line" :size="18" />
              </button>
            </div>
          </template>
          </div>

          <div
            v-if="loading || pendingSections"
            class="mt-8 flex items-center gap-[10px] text-[12px] text-[color:var(--fg-faint)]"
          >
            <q-spinner size="16px" color="primary" />
            <span>Загружаем рекомендации…</span>
          </div>

          <button v-if="failedSections.size && !pendingSections" type="button" class="mt-5 border-0 bg-transparent text-sm text-[color:var(--fg-dim)] hover:text-[color:var(--fg)]" @click="retry++">
            Не все разделы загрузились. <span class="underline underline-offset-4">Повторить</span>
          </button>

          <footer
            class="border-0 border-solid mt-9 flex flex-wrap items-center gap-x-4 gap-y-1.5 border-t border-[var(--line)] py-4 text-[11.5px] leading-relaxed text-[color:var(--fg-faint)]"
          >
            <span
              class="font-semibold text-[color:var(--fg-dim)]"
              :title="commitTitle"
              >mashiro{{ commit ? ` · ${commit}` : "" }}</span
            >
            <span>неофициальный десктоп-клиент Я.Музыки</span>
            <a
              class="cursor-pointer transition-colors hover:text-[color:var(--fg-dim)]"
              title="Открыть GitHub автора"
              @click.prevent="openAboutLink(AUTHOR_URL)"
              >автор: aeviww</a
            >
            <a
              class="cursor-pointer transition-colors hover:text-[color:var(--fg-dim)]"
              title="Лицензия проекта"
              @click.prevent="openAboutLink(LICENSE_URL)"
              >GPL-3.0</a
            >
            <span
              class="text-[color:color-mix(in_srgb,var(--fg-faint)_70%,transparent)]"
              >ООО «Яндекс» к проекту отношения не имеет</span
            >
          </footer>
        </div>
      </div>
    </q-scroll-area>
    <NavItemEditDialog
      v-model="sectionDialogOpen"
      title="Секция главной"
      :default-label="editingSection?.editorLabel || ''"
      :current-label="
        editingSectionId ? ui.settings.homeLabels?.[editingSectionId] || '' : ''
      "
      :can-edit-icon="false"
      :can-edit-label="true"
      @save="saveSectionDialog"
    />
  </q-page>
</template>

<script setup lang="ts">
import HomeShelf from "@/components/layout/HomeShelf.vue";
import WaveBackdrop from "@/components/player/WaveBackdrop.vue";
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowRef,
  watch,
} from "vue";
import { useRouter } from "vue-router";
import { Notify } from "quasar";
import { api } from "@/api/client";
import type {
  AlbumBrief,
  ConcertBrief,
  NeuroItem,
  Playlist,
  Track,
  WheelItem,
} from "@/api/types";
import { artistNames, plural, pluralWord } from "@/lib/format";
import { askConfirm, askText } from "@/lib/dialogs";
import { readCache, swr, writeCache } from "@/lib/cache";
import { vCopyable } from "@/lib/copyable";
import { appVersion, loadVersion } from "@/lib/version";
import { neuro, startNeuro } from "@/lib/neuro";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";
import { useStatsStore } from "@/stores/stats";
import { useUiStore } from "@/stores/ui/index";
import type { HomeSectionId } from "@/stores/ui/index";
import { ALL_HOME_SECTIONS } from "@/constants/navigation";
import ConcertCard from "@/components/common/ConcertCard.vue";

import NavItemEditDialog from "@/components/settings/NavItemEditDialog.vue";

interface RecentItem {
  id: string;
  title: string;
  subtitle: string;
  cover_url?: string | null;
  albumId: string | null;
  artistId: string;
}

const router = useRouter();
const player = usePlayerStore();
const library = useLibraryStore();
const stats = useStatsStore();
const ui = useUiStore();
const orderedHomeSections = computed(
  () => ui.settings.homeSections || [],
);
function sectionTitle(id: HomeSectionId, fallback: string): string {
  return ui.settings.homeLabels?.[id] || ALL_HOME_SECTIONS[id]?.label || fallback;
}

const homeEditMode = computed(() => ui.settings.homeEditMode);

function sectionEditorLabel(id: HomeSectionId): string {
  return (
    ui.settings.homeLabels?.[id] ||
    ALL_HOME_SECTIONS[id]?.editorLabel ||
    id
  );
}

const sectionDragId = ref<HomeSectionId | null>(null);
const sectionOver = ref<{ id: HomeSectionId; after: boolean } | null>(null);

function startSectionDrag(id: HomeSectionId, event: DragEvent) {
  if (!ui.settings.homeEditMode) {
    event.preventDefault();
    return;
  }
  sectionDragId.value = id;
  if (event.dataTransfer) {
    event.dataTransfer.setData("text/plain", id);
    event.dataTransfer.effectAllowed = "move";
  }
}

function endSectionDrag() {
  sectionDragId.value = null;
  sectionOver.value = null;
}

function onSectionDragOver(id: HomeSectionId, event: DragEvent) {
  if (!sectionDragId.value || sectionDragId.value === id) return;
  event.preventDefault();
  const el = event.currentTarget as HTMLElement | null;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  sectionOver.value = { id, after: event.clientY > rect.top + rect.height / 2 };
}

function onSectionDragLeave(id: HomeSectionId) {
  if (sectionOver.value?.id === id) sectionOver.value = null;
}

function onSectionDrop(id: HomeSectionId, event: DragEvent) {
  event.preventDefault();
  const drag = sectionDragId.value;
  if (!drag) return;
  ui.moveHomeSectionAround(drag, id, sectionOver.value?.after ?? false);
  endSectionDrag();
}

const sectionDialogOpen = ref(false);
const editingSectionId = ref<HomeSectionId | null>(null);
const editingSection = computed(() =>
  editingSectionId.value ? ALL_HOME_SECTIONS[editingSectionId.value] : null,
);

function openSectionDialog(id: HomeSectionId) {
  editingSectionId.value = id;
  sectionDialogOpen.value = true;
}

function saveSectionDialog(payload: { label?: string; icon?: string }) {
  const id = editingSectionId.value;
  if (!id) return;
  ui.setHomeSectionLabel(id, payload.label);
}
const playlists = computed(() => library.playlists);
const wheel = shallowRef<WheelItem[]>([]);
const releases = shallowRef<AlbumBrief[]>([]);
const concerts = shallowRef<ConcertBrief[]>([]);
const neuroItems = shallowRef<NeuroItem[]>([]);
const neuroStrip = ref<HTMLElement | null>(null);
const neuroCanLeft = ref(false);
const neuroCanRight = ref(false);

function updateNeuroArrows() {
  const el = neuroStrip.value;
  if (!el) {
    neuroCanLeft.value = false;
    neuroCanRight.value = false;
    return;
  }
  neuroCanLeft.value = el.scrollLeft > 4;
  neuroCanRight.value = el.scrollLeft + el.clientWidth < el.scrollWidth - 4;
}

function scrollNeuro(direction: 1 | -1) {
  const el = neuroStrip.value;
  if (!el) return;
  el.scrollBy({ left: direction * el.clientWidth, behavior: "smooth" });
}

watch(
  neuroItems,
  () => {
    void nextTick(updateNeuroArrows);
  },
  { flush: "post" },
);
const loading = computed(() => library.loading && !library.playlists.length && !wheel.value.length);



const recent = computed<RecentItem[]>(() => {
  const seen = new Set<string>();
  const out: RecentItem[] = [];
  for (let i = stats.events.length - 1; i >= 0 && out.length < 14; i--) {
    const e = stats.events[i];
    if (e.seconds < 20 || seen.has(e.id)) continue;
    seen.add(e.id);
    out.push({
      id: e.id,
      title: e.title,
      subtitle: e.artist,
      cover_url: e.cover,
      albumId: e.albumId ?? null,
      artistId: e.artistId,
    });
  }
  return out;
});

async function openRecent(item: RecentItem) {
  const to = item.albumId
    ? `/album/${item.albumId}`
    : item.artistId
      ? `/artist/${item.artistId}`
      : "";
  if (to) void router.push(to);
}

async function playRecent(item: RecentItem) {
  try {
    const track = await api.track(item.id);
    await player.playQueue([track], 0);
  } catch {
    Notify.create({ message: "Не удалось загрузить трек" });
  }
}

const hiddenWaves = ["встряхнуть", "назад к привычному"];

const feature = computed(() => {
  if (!ui.settings.homeResume) return null;
  const track = player.current;
  if (track) return { title: track.title, subtitle: artistNames(track.artists), cover_url: track.cover_url };
  return recent.value[0] ?? null;
});
const resumeLabel = computed(() => player.current && player.isPlaying ? "Пауза" : "Продолжить");
const resumeIcon = computed(() => player.current && player.isPlaying ? "mingcute:pause-fill" : "mingcute:play-fill");
function resume() {
  if (player.current) void player.toggle();
  else if (recent.value[0]) void playRecent(recent.value[0]);
}

const fab =
  "absolute bottom-[10px] right-[10px] flex h-[34px] w-[34px] cursor-pointer items-center justify-center rounded-full border-0 bg-[var(--accent)] p-0 text-[color:var(--on-accent)] opacity-0 translate-y-[6px] transition-[opacity,transform] duration-200 ease-out group-hover:opacity-100 group-hover:translate-y-0 focus-visible:opacity-100 focus-visible:translate-y-0";

const visiblePlaylists = computed(() => library.visiblePlaylists);

const waves = computed(() =>
  wheel.value.filter((item) => {
    if (item.kind !== "wave") return false;
    const name = (item.name ?? "").toLowerCase();
    return !hiddenWaves.some((h) => name.includes(h));
  }),
);
const picks = computed(() =>
  wheel.value.filter((item) => item.kind !== "wave"),
);

const greeting = computed(() => {
  const hour = new Date().getHours();
  if (hour < 6) return "доброй ночи";
  if (hour < 12) return "доброе утро";
  if (hour < 18) return "добрый день";
  return "добрый вечер";
});

async function playPlaylist(pl: Playlist) {
  try {
    const tracks =
      readCache<Track[]>(`playlist.${pl.kind}`) ??
      (await api.playlistTracks(pl.kind));
    if (!tracks.length) {
      Notify.create({ message: "Плейлист пуст" });
      return;
    }
    await player.playQueue(tracks, 0);
  } catch {
    Notify.create({ message: "Не удалось загрузить плейлист" });
  }
}

async function playPick(item: WheelItem) {
  if (item.kind === "album") {
    try {
      const album = await api.album(item.id);
      if (!album.tracks.length) {
        Notify.create({ message: "В альбоме нет доступных треков" });
        return;
      }
      await player.playQueue(album.tracks, 0);
    } catch {
      Notify.create({ message: "Не удалось загрузить альбом" });
    }
    return;
  }
  waveFrom(item);
}

function openWave() {
  if (!player.waveActive) void player.startWave(undefined, "Моя волна");
  else if (!player.isPlaying) void player.toggle();
  void router.push("/wave");
}

function waveFrom(item: WheelItem) {
  const station =
    item.kind === "artist" ? `artist:${item.id}` : `album:${item.id}`;
  void player.startWave(station, item.name);
  void router.push("/wave");
}

function playWave(item: WheelItem) {
  void player.startWave(item.station || item.id, item.name);
  void router.push("/wave");
}

function openPick(item: WheelItem) {
  if (item.kind === "album") void router.push(`/album/${item.id}`);
  else if (item.kind === "artist") void router.push(`/artist/${item.id}`);
}

function syncCache() {
  writeCache("home.playlists", playlists.value);
}

async function rename(pl: Playlist) {
  const next = await askText({
    title: "Переименовать плейлист",
    value: pl.title,
    placeholder: "Название плейлиста",
  });
  if (!next || next === pl.title) return;
  if (await library.renamePlaylist(pl.kind, next)) {
    pl.title = next;
    syncCache();
  }
}

async function removePlaylist(pl: Playlist) {
  const ok = await askConfirm({
    title: "Удалить плейлист?",
    message: `«${pl.title}» исчезнет из Яндекс Музыки.`,
    okLabel: "Удалить",
    danger: true,
  });
  if (!ok) return;
  if (await library.deletePlaylist(pl.kind)) {
    syncCache();
  }
}

const pendingSections = ref(0);
const failedSections = ref(new Set<string>());
const retry = ref(0);

function loadSection<T>(ids: HomeSectionId[], key: string, fetcher: () => Promise<T[]>, target: { value: T[] }) {
  watch(
    [() => ids.some(id => orderedHomeSections.value.includes(id)), retry],
    ([visible], _, cleanup) => {
      failedSections.value.delete(key);
      if (!visible) {
        target.value = [];
        return;
      }
      let active = true;
      let pending = !target.value.length;
      if (pending) pendingSections.value++;
      const finish = () => {
        if (pending) pendingSections.value--;
        pending = false;
      };
      cleanup(() => {
        active = false;
        finish();
      });
      void swr(key, fetcher, {
        maxAge: 120000,
        onData: data => {
          if (active) target.value = data;
          finish();
        },
        onError: () => {
          if (active && !target.value.length) failedSections.value.add(key);
        },
        onSettled: finish,
      });
    },
    { immediate: true },
  );
}

loadSection(["concerts"], "home.concerts", () => api.concertsFeed(), concerts);
loadSection(["waves", "picks"], "home.wheel", () => api.wheel(), wheel);
loadSection(["releases"], "home.newReleases.v2", () => api.newReleases(), releases);
loadSection(["neuro"], "home.neuro", () => api.neuroItems(), neuroItems);

onMounted(() => {
  void loadVersion();
  void nextTick(updateNeuroArrows);
  window.addEventListener("resize", updateNeuroArrows);
});

onBeforeUnmount(() => {
  window.removeEventListener("resize", updateNeuroArrows);
});

function playNeuro(item: NeuroItem) {
  if (neuro.item?.id === item.id && neuro.playing) {
    Notify.create({ message: "Уже играет: " + item.title });
    return;
  }
  void startNeuro(item);
}

const AUTHOR_URL = "https://github.com/aeviww";
const LICENSE_URL = "https://www.gnu.org/licenses/gpl-3.0.html";

const commit = computed(() => appVersion.value.hash);
const commitTitle = computed(
  () => `сборка от коммита ${appVersion.value.hash} · ${appVersion.value.date}`,
);

function openAboutLink(url: string) {
  void api.openExternal(url);
}

async function playAlbum(id: string) {
  try {
    const album = await api.album(id);
    if (!album.tracks.length) {
      Notify.create({ message: "В альбоме нет доступных треков" });
      return;
    }
    await player.playQueue(album.tracks, 0);
  } catch {
    Notify.create({ message: "Не удалось загрузить альбом" });
  }
}
</script>
