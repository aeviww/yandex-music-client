<template>
  <q-page
    class="h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !overflow-hidden"
  >
    <q-scroll-area class="h-full w-full overscroll-contain">
      <div class="min-w-0">
        <div
          class="mx-auto w-full max-w-[1240px] px-[var(--page-padding,40px)]"
        >
          <header
            class="border-0 border-solid flex flex-wrap items-end justify-between gap-y-[20px] gap-x-[36px] border-b border-[var(--line)] pt-[var(--page-top-gap)] px-0 pb-[var(--space)] max-[720px]:items-start max-[720px]:pb-[24px]"
          >
            <div class="min-w-0">
              <time class="mb-3 block text-[11px] font-semibold uppercase tracking-[0.16em] text-[color:var(--accent)]">{{ new Date().toLocaleDateString('ru-RU', { weekday: 'long', day: 'numeric', month: 'long' }) }}</time>
              <h1
                class="m-0 text-[length:var(--page-title)] font-semibold leading-[1.05] tracking-[-0.05em]"
              >
                {{ greeting
                }}<template v-if="userName">, {{ userName }}</template>
              </h1>

            </div>

            <div class="flex flex-wrap gap-[10px] pb-[3px] max-[720px]:pb-0">
              <button :class="quickPrimary" type="button" @click="openWave">
                <Icon name="mingcute:wave-line" :size="16" class="flex-none" />
                <span>Моя волна</span>
              </button>
              <button
                :class="quickGhost"
                type="button"
                @click="router.push('/playlists')"
              >
                <Icon
                  name="mingcute:book-2-line"
                  :size="15"
                  class="flex-none"
                />
                <span>Коллекция</span>
              </button>
              <button
                :class="quickGhost"
                type="button"
                @click="router.push('/search')"
              >
                <Icon
                  name="mingcute:search-2-line"
                  :size="15"
                  class="flex-none"
                />
                <span>Поиск</span>
              </button>
            </div>
          </header>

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
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('playlists', 'для тебя') }}
              </h2>
              <button
                class="inline-flex items-center p-0 border-0 bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[13px] gap-[4px] whitespace-nowrap appearance-none transition-colors hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.6]"
                type="button"
                @click="router.push('/playlists')"
              >
                <span>смотреть всё</span>
                <Icon name="mingcute:arrow-right-line" :size="13" />
              </button>
            </div>

            <div :class="[strip, colsLg]">
              <div
                v-for="pl in visiblePlaylists"
                :key="pl.kind"
                class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                @click="router.push(`/playlists/${pl.kind}`)"
              >
                <div
                  class="!rounded-[var(--art-radius)] relative aspect-square w-full rounded-[var(--radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block"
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
                    class="text-[color:var(--fg-faint)]"
                  />

                  <button
                    :class="fab"
                    type="button"
                    title="Слушать"
                    @click.stop="playPlaylist(pl)"
                  >
                    <Icon name="mingcute:play-fill" :size="15" />
                  </button>

                  <span
                    v-if="library.isPinned(pl.kind)"
                    class="absolute left-[10px] top-[10px] flex h-[24px] w-[24px] items-center justify-center rounded-full bg-black/55 text-[color:var(--fg)]"
                    title="Закреплён в боковой панели"
                  >
                    <Icon name="mingcute:pin-2-line" :size="11" />
                  </span>
                </div>

                <div
                  v-copyable
                  class="mt-[9px] text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] truncate"
                >
                  {{ pl.title }}
                </div>
                <div
                  class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-faint)] truncate"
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
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playPlaylist(pl)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Слушать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="router.push(`/playlists/${pl.kind}`)"
                    >
                      <Icon name="mingcute:playlist-2-line" :size="17" />
                      <span>Открыть плейлист</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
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
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="rename(pl)"
                    >
                      <Icon name="mingcute:pencil-line" :size="17" />
                      <span>Переименовать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="library.setPlaylistPublic(pl.kind, true)"
                    >
                      <Icon name="mingcute:share-2-line" :size="17" />
                      <span>Сделать публичным</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="library.setPlaylistPublic(pl.kind, false)"
                    >
                      <Icon name="mingcute:user-2-line" :size="17" />
                      <span>Сделать личным</span>
                    </div>

                    <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />

                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:#f87171] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:#f87171] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="removePlaylist(pl)"
                    >
                      <Icon name="mingcute:delete-2-line" :size="17" />
                      <span>Удалить плейлист</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </div>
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

          <template v-else-if="sectionId === 'releases'">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('releases', 'новые релизы') }}
              </h2>
            </div>

            <div :class="[strip, colsSm]">
              <template v-if="releases.length">
                <div
                  v-for="a in releases"
                  :key="a.id"
                  class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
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
                      class="text-[color:var(--fg-faint)]"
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
                    class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-faint)] truncate"
                  >
                    {{ a.artist || a.year || "" }}
                  </div>
                </div>
              </template>

              <template v-else>
                <div v-for="n in 12" :key="n" class="min-w-0">
                  <div
                    class="relative aspect-square w-full overflow-hidden rounded-[var(--radius-item)] bg-[var(--surface)]"
                  />
                  <div
                    class="mt-[10px] h-[11px] w-[70%] rounded bg-[var(--surface)]"
                  />
                  <div
                    class="mt-[6px] h-[9px] w-[45%] rounded bg-[var(--surface)]"
                  />
                </div>
              </template>
            </div>
          </template>

          <template v-else-if="sectionId === 'picks' && picks.length">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('picks', 'новое для тебя') }}
              </h2>
            </div>

            <div :class="[strip, colsSm]">
              <div
                v-for="p in picks"
                :key="`${p.kind}-${p.id}`"
                class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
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
                    class="text-[color:var(--fg-faint)]"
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
                  class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-faint)] truncate"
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
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playPick(p)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Слушать</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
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
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="waveFrom(p)"
                    >
                      <Icon name="mingcute:wave-line" :size="17" />
                      <span>Волна по этому</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </div>
          </template>

          <template v-else-if="sectionId === 'waves' && waves.length">
            <div
              class="flex items-baseline justify-between mt-[calc(var(--space)*2)] mx-0 mb-4 gap-[12px] max-[720px]:mt-[34px]"
            >
              <h2
                class="m-0 text-[length:var(--section-title)] font-semibold leading-[1.15] tracking-[-0.03em]"
              >
                {{ sectionTitle('waves', 'миксы для тебя') }}
              </h2>
              <button
                class="inline-flex items-center p-0 border-0 bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[13px] gap-[4px] whitespace-nowrap appearance-none transition-colors hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.6]"
                type="button"
                @click="router.push('/wave')"
              >
                <span>смотреть всё</span>
                <Icon name="mingcute:arrow-right-line" :size="13" />
              </button>
            </div>

            <div :class="[strip, colsMd]">
              <div
                v-for="w in waves"
                :key="w.id"
                class="group relative min-w-0 rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-200 ease-out hover:bg-[var(--surface)]"
                @click="playWave(w)"
              >
                <div
                  class="relative aspect-square w-full rounded-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:h-full [&_img]:w-full [&_img]:object-cover [&_img]:block [background-color:attr(data-tint_type(<color>),var(--surface-2))]"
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
                    class="text-[color:var(--fg-faint)]"
                  />

                  <span :class="fab" title="Запустить">
                    <Icon name="mingcute:play-fill" :size="15" />
                  </span>
                </div>

                <div
                  v-copyable
                  class="mt-[9px] text-[calc(13px*var(--text-scale,1))] font-semibold leading-[1.35] tracking-[-0.015em] overflow-hidden [display:-webkit-box] [-webkit-line-clamp:2] [-webkit-box-orient:vertical]"
                >
                  {{ w.name }}
                </div>
                <div
                  class="mt-[3px] text-[12px] leading-[1.45] text-[color:var(--fg-faint)] truncate"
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
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="playWave(w)"
                    >
                      <Icon name="mingcute:play-fill" :size="17" />
                      <span>Запустить волну</span>
                    </div>
                    <div
                      class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap transition-[background,color] duration-100 hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:h-[15px] [&_svg]:w-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors hover:[&_svg]:text-[color:var(--fg)] [&>span]:min-w-0 [&>span]:overflow-hidden [&>span]:text-ellipsis"
                      v-close-popup
                      @click="router.push('/wave')"
                    >
                      <Icon name="mingcute:wave-line" :size="17" />
                      <span>Открыть страницу волны</span>
                    </div>
                  </div>
                </q-menu>
              </div>
            </div>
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
            v-if="loading"
            class="mt-8 flex items-center gap-[10px] text-[12px] text-[color:var(--fg-faint)]"
          >
            <q-spinner size="16px" color="primary" />
            <span>Загружаем рекомендации…</span>
          </div>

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
    <PanelTransition>
      <HomeEditor v-if="homeEditMode" />
    </PanelTransition>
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
import PanelTransition from "@/components/common/PanelTransition.vue";
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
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
import HomeEditor from "@/components/layout/HomeEditor.vue";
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
const playlists = ref<Playlist[]>([]);
const wheel = ref<WheelItem[]>([]);
const releases = ref<AlbumBrief[]>([]);
const concerts = ref<ConcertBrief[]>([]);
const neuroItems = ref<NeuroItem[]>([]);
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
const loading = ref(false);

const userName = ref("");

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

const strip =
  "grid grid-rows-[auto] auto-rows-[0px] gap-x-[var(--space)] gap-y-0 overflow-hidden";
const colsLg = "grid-cols-[repeat(auto-fill,minmax(calc(var(--card-size)+32px),1fr))]";
const colsMd = "grid-cols-[repeat(auto-fill,minmax(var(--card-size),1fr))]";
const colsSm = "grid-cols-[repeat(auto-fill,minmax(calc(var(--card-size)-12px),1fr))]";
const quickPrimary =
  "flex h-10 flex-nowrap items-center gap-[9px] rounded-[var(--radius-item)] border-0 bg-[var(--accent)] px-4 text-[13px] font-semibold text-[color:var(--on-accent)] transition-opacity hover:opacity-90 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]";
const quickGhost =
  "flex h-10 flex-nowrap items-center gap-[9px] rounded-[var(--radius-item)] border border-[var(--line)] px-4 text-[13px] font-medium text-[color:var(--fg-dim)] transition-colors hover:bg-[var(--hover)] hover:text-[var(--fg)] focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--fg)]";

const fab =
  "absolute bottom-[10px] right-[10px] flex h-[34px] w-[34px] cursor-pointer items-center justify-center rounded-full border-0 bg-[var(--accent)] p-0 text-[color:var(--on-accent)] opacity-0 translate-y-[6px] transition-[opacity,transform] duration-200 ease-out group-hover:opacity-100 group-hover:translate-y-0";

const visiblePlaylists = computed(() =>
  playlists.value.filter((pl) => !library.isHidden(pl.kind)),
);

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
  void player.startWave(undefined, "Моя волна");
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
    playlists.value = playlists.value.filter((item) => item.kind !== pl.kind);
    syncCache();
  }
}

watch(
  () => orderedHomeSections.value.includes("concerts"),
  (visible) => {
    if (!visible) return;
    concerts.value = readCache<ConcertBrief[]>("home.concerts") ?? [];
    void swr<ConcertBrief[]>("home.concerts", () => api.concertsFeed(), {
      onData: (data) => {
        concerts.value = data;
      },
    });
  },
  { immediate: true },
);

onMounted(() => {
  void loadVersion();
  playlists.value = readCache<Playlist[]>("home.playlists") ?? [];
  wheel.value = readCache<WheelItem[]>("home.wheel") ?? [];
  releases.value = readCache<AlbumBrief[]>("home.newReleases.v2") ?? [];
  loading.value = !playlists.value.length && !wheel.value.length;

  void swr<Playlist[]>("home.playlists", () => api.playlists(), {
    onData: (data) => {
      playlists.value = data;
    },
    onSettled: () => {
      loading.value = false;
    },
  });

  void swr<WheelItem[]>("home.wheel", () => api.wheel(), {
    onData: (data) => {
      wheel.value = data;
    },
    onSettled: () => {
      loading.value = false;
    },
  });

  void swr<AlbumBrief[]>("home.newReleases.v2", () => api.newReleases(), {
    onData: (data) => {
      releases.value = data;
    },
  });

  neuroItems.value = readCache<NeuroItem[]>("home.neuro") ?? [];
  void nextTick(updateNeuroArrows);
  void swr<NeuroItem[]>("home.neuro", () => api.neuroItems(), {
    onData: (data) => {
      neuroItems.value = data;
    },
  });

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
