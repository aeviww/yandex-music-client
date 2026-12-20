<template>
  <q-page
    class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden"
  >
    <q-scroll-area class="flex-auto min-h-0" :content-style="{ width: '100%' }" :content-active-style="{ width: '100%' }" @scroll="onScroll">
      <div class="pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-[46px]">
        <div v-if="loading" class="flex items-center justify-center h-[300px]">
          <q-spinner size="26px" color="primary" />
        </div>

        <template v-else-if="artist">
          <div
            class="flex items-center flex-nowrap gap-[calc(var(--space)+12px)] rounded-[var(--radius-card)] min-w-0 overflow-hidden max-h-[520px] [transition:max-height_0.34s_ease,opacity_0.24s_ease,transform_0.34s_ease,margin_0.34s_ease] max-[1360px]:gap-[20px] max-[1024px]:gap-4"
            :class="{
              'max-h-0 opacity-[0] mb-0 pointer-events-none translate-y-[-8px]':
                headerCollapsed,
            }"
          >
            <div
              class="size-[min(calc(var(--card-size)+64px),22vw,32vh)] rounded-[var(--radius)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block"
              :class="{ 'group/zoom cursor-pointer relative': coverImages.length }"
              @click="openViewer"
            >
              <img
                v-if="artist.cover_url"
                loading="lazy"
                decoding="async"
                :src="artist.cover_url"
              />
              <Icon
                v-else
                name="ph:users-three"
                :size="56"
                class="text-[color:var(--fg-faint)]"
              />
              <div v-if="coverImages.length" class="absolute inset-0 flex items-center justify-center bg-black/30 text-white opacity-0 transition-opacity group-hover/zoom:opacity-100">
                <Icon name="ph:square" :size="22" />
              </div>
              <div v-if="coverImages.length > 1" class="absolute right-2 bottom-2 bg-black/60 rounded-[var(--radius-control)] px-2 py-1 text-xs text-white">
                {{ coverImages.length }} фото
              </div>
            </div>

            <div
              class="flex-1 min-w-0 pb-[4px] max-[1024px]:w-full max-[1024px]:pb-0"
            >
              <div class="text-[12px] text-[color:var(--fg-dim)]">Артист <span v-if="artist.genres?.length"> · {{ artist.genres.slice(0, 3).join(" / ") }}</span></div>
              <div
                class="text-[length:var(--release-title)] leading-[1.05] font-semibold tracking-[-0.045em] mt-[6px] mx-0 mb-[10px] break-words max-[1024px]:mt-[4px] max-[1024px]:mx-0 max-[1024px]:mb-[8px]"
              >
                <span v-copyable>{{ artist.name }}</span>
                <AiTag :show="isAiArtistPage" />
              </div>

              <div
                class="flex items-baseline flex-wrap gap-y-0 gap-x-[6px] text-[13px] text-[color:var(--fg-dim)] min-w-0 max-[760px]:text-[12px] [&>span]:whitespace-nowrap"
              >
                <span v-if="artist.listeners">
                  {{ formatCount(artist.listeners) }}
                  {{
                    pluralWord(
                      artist.listeners,
                      "слушатель",
                      "слушателя",
                      "слушателей",
                    )
                  }}
                  в месяц
                </span>
                <span v-if="artist.likes" class="text-[color:var(--fg-faint)]">
                  · {{ formatCount(artist.likes) }}
                  {{ pluralWord(artist.likes, "лайк", "лайка", "лайков") }}
                </span>
                <span
                  v-if="artist.tracks_count"
                  class="text-[color:var(--fg-faint)]"
                >
                  · {{ plural(artist.tracks_count, "трек", "трека", "треков") }}
                </span>
                <span
                  v-if="artist.albums_count"
                  class="text-[color:var(--fg-faint)]"
                >
                  ·
                  {{
                    plural(artist.albums_count, "альбом", "альбома", "альбомов")
                  }}
                </span>
              </div>

              <div
                class="flex items-center gap-[8px] flex-wrap mt-[22px] select-none max-[1180px]:gap-[7px] max-[1180px]:mt-[16px] max-[1024px]:mt-[14px] max-[760px]:[&_.btn_span]:hidden max-[760px]:[&_.btn-solid_span]:hidden max-[760px]:[&_.btn]:px-[12px] max-[760px]:[&_.btn-solid]:px-[12px] [&_.btn]:whitespace-nowrap [&_.btn-solid]:whitespace-nowrap"
              >
                <button
                  class="inline-flex items-center justify-center gap-[7px] h-[34px] px-[18px] py-0 border-0 rounded-[var(--radius-control)] bg-[var(--accent)] text-[color:var(--on-accent)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-opacity duration-[120ms] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!popular.length"
                  @click="playPopular(0)"
                >
                  <Icon name="ph:play-fill" :size="15" />
                  <span>Слушать</span>
                </button>

                <button
                  class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!popular.length"
                  @click="shufflePlay"
                >
                  <Icon name="ph:shuffle" :size="15" />
                  <span>Перемешать</span>
                </button>

                <button
                  class="inline-flex items-center justify-center gap-[7px] h-[32px] px-[14px] py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] font-medium cursor-pointer transition-[background,border-color,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  @click="playArtistWave"
                >
                  <Icon name="ph:waves" :size="15" />
                  <span>Волна по артисту</span>
                </button>

                <TrailerButton
                  kind="artist"
                  :id="artist.id"
                  heading="Трейлер артиста"
                  :subtitle="artist.name"
                  :cover="artist.cover_url"
                  :play-full="() => playPopular(0)"
                />

                <div class="inline-flex shrink-0 items-center gap-1">
                  <MusicPins :pin="{ kind: 'artist', id: props.id, name: artist.name, cover: artist.cover_url }" />
                  <button
                    class="flex items-center justify-center text-[color:var(--fg-faint)] cursor-pointer p-0 border-0 appearance-none transition-[background,color] duration-[120ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] w-[30px] h-[30px] rounded-[var(--radius-control)]"
                    type="button"
                    title="Ещё"
                  >
                    <Icon name="ph:dots-three-vertical-bold" :size="18" />
                    <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                      class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                      anchor="bottom left"
                      self="top left"
                    >
                      <div
                        class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[224px]"
                      >
                        <div
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          :class="{ disabled: !popular.length }"
                          v-close-popup
                          @click="enqueuePopular"
                        >
                          <Icon name="ph:plus-circle" :size="17" />
                          <span>Популярное в очередь</span>
                        </div>
                        <div
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          v-close-popup
                          @click="openAllTracks"
                        >
                          <Icon name="ph:book-open" :size="17" />
                          <span>Все треки артиста</span>
                        </div>
                        <div
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          v-close-popup
                          @click="copyTitle"
                        >
                          <Icon name="ph:copy" :size="17" />
                          <span>Скопировать имя</span>
                        </div>
                        <div
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          v-close-popup
                          @click="copyLink"
                        >
                          <Icon name="ph:share-network" :size="17" />
                          <span>Скопировать ссылку</span>
                        </div>
                        <div
                          v-if="coverImages.length"
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          v-close-popup
                          @click="openViewer"
                        >
                          <Icon name="ph:square" :size="17" />
                          <span>{{
                            coverImages.length > 1
                              ? "Все фото артиста"
                              : "Открыть фото"
                          }}</span>
                        </div>
                      </div>
                    </q-menu>
                  </button>
                </div>
              </div>

              <div
                class="flex flex-wrap mt-[10px] gap-[6px] max-[900px]:mt-[8px]"
              >
                <button
                  v-if="normalizedLinks.length"
                  class="border-0 gap-1.5 inline-flex items-center h-[30px] px-[14px] py-0 rounded-[var(--radius-control)] bg-[var(--surface)] text-[color:var(--fg-dim)] text-[13px] font-medium cursor-pointer select-none transition-[background,color] duration-[140ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                  type="button"
                >
                  <span>Ссылки и соцсети</span>
                  <span class="bg-[var(--surface-2)] text-xs px-1.5 rounded-[var(--radius-control)]">{{ normalizedLinks.length }}</span>
                  <Icon name="ph:caret-down" :size="12" />

                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                    class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                    anchor="bottom left"
                    self="top left"
                  >
                    <div
                      class="max-h-[340px] overflow-y-auto p-1 min-w-[236px] max-w-[260px] overflow-x-hidden"
                    >
                      <template v-if="officialLinks.length">
                        <div class="px-3 pt-2 pb-1 text-[10px] uppercase tracking-widest text-[color:var(--fg-dim)]">Официальные</div>
                        <div
                          v-for="link in officialLinks"
                          :key="link.href"
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          :title="link.href"
                          v-close-popup
                          @click="openLink(link.href)"
                        >
                          <Icon :name="iconForLink(link)" :size="16" />
                          <span class="min-w-0 flex-1 truncate">{{ link.title }}</span>
                        </div>
                      </template>

                      <template v-if="socialLinks.length">
                        <div class="px-3 pt-2 pb-1 text-[10px] uppercase tracking-widest text-[color:var(--fg-dim)]">Соцсети</div>
                        <div
                          v-for="link in socialLinks"
                          :key="link.href"
                          class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                          :title="link.href"
                          v-close-popup
                          @click="openLink(link.href)"
                        >
                          <Icon :name="iconForLink(link)" :size="16" />
                          <span class="min-w-0 flex-1 truncate">{{ link.title }}</span>
                        </div>
                      </template>
                    </div>
                  </q-menu>
                </button>

                <button
                  class="border-0 gap-1.5 inline-flex items-center h-[30px] px-[14px] py-0 rounded-[var(--radius-control)] bg-[var(--surface)] text-[color:var(--fg-dim)] text-[13px] font-medium cursor-pointer select-none transition-[background,color] duration-[140ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                  type="button"
                  @click="infoOpen = true"
                >
                  <span>Подробнее</span>
                </button>
              </div>
            </div>
          </div>

          <p
            v-if="artist.description"
            class="max-w-[760px] max-[1024px]:max-w-full mt-[22px] mx-0 mb-0 overflow-hidden text-[color:var(--fg-dim)] text-[13px] leading-[1.55] [display:-webkit-box] [-webkit-box-orient:vertical] [-webkit-line-clamp:4]"
          >
            {{ artist.description }}
          </p>

          <p v-if="artist.labels?.length" class="mt-3 text-sm text-[color:var(--fg-dim)]">
            Лейблы релизов: {{ artist.labels.join(", ") }}
          </p>
          <ArtistSupport :id="artist.id" :fallback="artist.donation" />
          <template v-if="popular.length">
            <div
              class="flex items-end justify-between mt-[34px] mx-0 mb-[12px] gap-[12px]"
            >
              <div
                class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em]"
              >
                Популярное
              </div>
              <button
                class="inline-flex items-center p-0 border-0 bg-transparent text-[color:var(--fg-faint)] cursor-pointer text-[12px] gap-[4px] whitespace-nowrap appearance-none transition-colors hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.6]"
                type="button"
                @click="openAllTracks"
              >
                <span>Все треки</span>
                <Icon name="ph:caret-right" :size="15" />
              </button>
            </div>

            <div
              class="flex items-center gap-[14px] h-[32px] px-[12px] py-0 text-[10px] font-medium tracking-[0.12em] uppercase text-[color:var(--fg-dim)] border-0 border-b border-solid border-[var(--line)]"
            >
              <div class="w-[20px] text-center">#</div>
              <div class="w-[34px]" />
              <div class="min-w-0 flex-1">Название</div>
              <div class="w-[40px] text-right">Время</div>
            </div>

            <LazyTracks v-slot="{ item, index }" :items="popular">
              <TrackRow
                :track="item"
                :index="index"
                @play="playPopular(index)"
              />
            </LazyTracks>
          </template>

          <template v-if="artist.albums.length">
            <div
              class="flex items-end justify-between mt-[34px] mx-0 mb-[12px] gap-[12px]"
            >
              <div
                class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em]"
              >
                Альбомы
              </div>
              <div class="flex items-center gap-[8px] ml-auto">
                <SortMenu v-model="albumSort" v-model:direction="albumDir" :options="albumSortOptions" />
              </div>
            </div>

            <div class="grid grid-cols-[repeat(auto-fill,minmax(min(100%,var(--card-size)),1fr))] gap-[var(--space)]">
              <div v-for="album in sortedAlbums" :key="album.id">
                <div
                  class="group relative min-w-0 w-full rounded-[var(--radius-card)] p-1 cursor-pointer transition-[background] duration-[160ms] hover:bg-[var(--surface)]"
                  @click="router.push(`/album/${album.id}`)"
                >
                  <div
                    class="!rounded-[var(--art-radius)] relative w-full aspect-square overflow-hidden bg-[var(--surface-2)] flex items-center justify-center flex-none [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block rounded-[var(--radius-item)]"
                  >
                    <img
                      v-if="album.cover_url"
                      loading="lazy"
                      decoding="async"
                      :src="album.cover_url"
                    />
                    <Icon
                      v-else
                      name="ph:images"
                      :size="26"
                      class="text-[color:var(--fg-faint)]"
                    />

                    <div
                      v-if="album.id === latestAlbumId"
                      class="absolute left-[6px] top-[6px] px-[8px] py-[2px] rounded-[var(--radius-control)] text-[10px] font-semibold leading-[1.4] tracking-[0.2px] bg-[var(--accent)] text-[color:var(--on-accent)] pointer-events-none z-[2]"
                    >
                      Последний релиз
                    </div>

                    <button
                      class="absolute right-[8px] bottom-[8px] flex w-[34px] h-[34px] items-center justify-center p-0 border-0 rounded-[calc(var(--radius)*1.5)] bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer opacity-0 translate-y-[6px] transition-[opacity,transform] duration-200 ease-out group-hover:opacity-[1] group-hover:translate-y-0"
                      type="button"
                      title="Слушать альбом"
                      @click.stop="playAlbum(album.id)"
                    >
                      <Icon name="ph:play-fill" :size="16" />
                    </button>
                  </div>

                  <div
                    v-copyable
                    class="mt-2 text-[calc(13px*var(--text-scale,1))] font-medium truncate"
                  >
                    {{ album.title }}
                  </div>
                  <div
                    class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]"
                  >
                    {{ album.year || "" }}
                  </div>

                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                    context-menu
                    touch-position
                    class="bg-[var(--surface-2)] border border-solid border-[var(--line)] rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                  >
                    <div
                      class="p-[4px] max-w-[260px] overflow-x-hidden min-w-[200px]"
                    >
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="playAlbum(album.id)"
                      >
                        <Icon name="ph:play-fill" :size="17" />
                        <span>Слушать альбом</span>
                      </div>
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:flex-none [&_svg]:text-[color:var(--fg-faint)] [&_svg]:transition-colors [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="router.push(`/album/${album.id}`)"
                      >
                        <Icon name="ph:images" :size="17" />
                        <span>Открыть альбом</span>
                      </div>
                    </div>
                  </q-menu>
                </div>
              </div>
            </div>
          </template>

          <ArtistClips :id="artist.id" :artist="artist.name" :initial="artist.clips" />

          <template v-if="concerts.length">
            <div
              class="flex items-end justify-between mt-[34px] mx-0 mb-[12px] gap-[12px]"
            >
              <div class="flex items-baseline gap-[8px]">
                <div
                  class="text-[length:var(--section-title)] font-semibold tracking-[-0.035em]"
                >
                  Концерты
                </div>
                <span class="text-[12px] text-[color:var(--fg-faint)]">
                  {{ pluralWord(concerts.length, "концерт", "концерта", "концертов") }}
                </span>
              </div>

              <button
                v-if="concerts.length > INITIAL_CONCERT_LIMIT"
                class="inline-flex items-center p-0 border-0 bg-transparent text-[color:var(--fg-faint)] cursor-pointer text-[12px] gap-[4px] whitespace-nowrap appearance-none transition-colors hover:text-[color:var(--fg)]"
                type="button"
                @click="showAllConcerts = !showAllConcerts"
              >
                <span>{{ showAllConcerts ? "Свернуть" : `Все ${concerts.length}` }}</span>
                <Icon
                  :name="showAllConcerts ? 'ph:caret-up' : 'ph:caret-down'"
                  :size="15"
                />
              </button>
            </div>

            <div class="grid grid-cols-4 gap-[14px] max-[1100px]:grid-cols-3 max-[860px]:grid-cols-2 max-[560px]:grid-cols-1">
              <ConcertCard
                v-for="c in displayedConcerts"
                :key="c.id"
                :concert="c"
                :artist-id="artist.id"
                width="100%"
              />
            </div>

            <div
              v-if="concerts.length > INITIAL_CONCERT_LIMIT"
              class="mt-[16px] flex justify-center"
            >
              <button
                class="inline-flex items-center justify-center gap-[6px] h-[32px] px-[18px] rounded-[8px] bg-[var(--surface)] border border-solid border-[color:var(--line)] text-[color:var(--fg-dim)] text-[12.5px] font-medium cursor-pointer transition-colors hover:bg-[var(--hover)] hover:text-[color:var(--fg)] select-none"
                type="button"
                @click="showAllConcerts = !showAllConcerts"
              >
                <span>{{ showAllConcerts ? "Свернуть концерты" : `Ещё ${concerts.length - INITIAL_CONCERT_LIMIT}...` }}</span>
                <Icon
                  :name="showAllConcerts ? 'ph:caret-up' : 'ph:caret-down'"
                  :size="14"
                />
              </button>
            </div>
          </template>

          <SimilarArtists :id="artist.id" />

          <ImageViewer
            v-model:open="viewerOpen"
            :images="coverImages"
            :title="artist.name"
          />

          <ArtistInfoDialog
            v-model:open="infoOpen"
            :artist="artist"
            :links="normalizedLinks"
          />
        </template>

        <div
          v-else
          class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]"
        >
          Не удалось загрузить артиста
        </div>
      </div>
    </q-scroll-area>
  </q-page>
</template>

<script setup lang="ts">
import MusicPins from "@/components/MusicPins.vue";
import SimilarArtists from "@/components/SimilarArtists.vue";
import ArtistSupport from "@/components/ArtistSupport.vue";
import ArtistClips from "@/components/ArtistClips.vue";
import SortMenu from "@/components/common/SortMenu.vue";
import { computed, onMounted, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { Notify } from "quasar";
import { api } from "@/api/client";

import type { ArtistLink, ArtistPage, ConcertBrief } from "@/api/types";
import LazyTracks from "@/components/common/LazyTracks.vue";
import TrackRow from "@/components/common/TrackRow.vue";
import ImageViewer from "@/components/common/ImageViewer.vue";
import ArtistInfoDialog from "@/components/dialog/ArtistInfoDialog.vue";
import AiTag from "@/components/common/AiTag.vue";
import TrailerButton from "@/components/common/TrailerButton.vue";
import ConcertCard from "@/components/common/ConcertCard.vue";
import { plural, pluralWord } from "@/lib/format";
import { readCache, swr } from "@/lib/cache";
import { recordArtistStats } from "@/lib/artistStats";
import { ensureAiArtists, isAiArtist } from "@/lib/aiTag";
import { copyText } from "@/lib/clipboard";
import { vCopyable } from "@/lib/copyable";
import { artistUrl } from "@/lib/links";
import { usePlayerStore } from "@/stores/player/index";

const props = defineProps<{ id: string }>();
const concerts = ref<ConcertBrief[]>([]);
const INITIAL_CONCERT_LIMIT = 4;
const showAllConcerts = ref(false);
const displayedConcerts = computed(() => {
  if (showAllConcerts.value || concerts.value.length <= INITIAL_CONCERT_LIMIT) {
    return concerts.value;
  }
  return concerts.value.slice(0, INITIAL_CONCERT_LIMIT);
});

async function loadConcerts() {
  const cacheKey = `artist.concerts.${props.id}`;
  const cached = readCache<ConcertBrief[]>(cacheKey);
  if (cached) concerts.value = cached;

  try {
    await swr<ConcertBrief[]>(cacheKey, () => api.artistConcerts(props.id), {
      onData: (data) => {
        concerts.value = data;
      },
    });
  } catch {
    if (!cached) concerts.value = [];
  }
}

const router = useRouter();
const player = usePlayerStore();
const artist = ref<ArtistPage | null>(null);
const loading = ref(false);
const popular = computed(() => artist.value?.tracks ?? []);
const viewerOpen = ref(false);
const infoOpen = ref(false);
const headerCollapsed = ref(false);

type AlbumSort = "year" | "title";
const albumSort = ref<AlbumSort>("year");
const albumDir = ref<"asc" | "desc">("desc");
const albumSortOptions: Array<{ id: AlbumSort; label: string }> = [
  { id: "year", label: "По году" },
  { id: "title", label: "По названию" },
];
const sortedAlbums = computed(() => {
  const list = [...(artist.value?.albums ?? [])];
  list.sort((a, b) => {
    if (albumSort.value === "year") return (a.year || 0) - (b.year || 0);
    return (a.title || "").localeCompare(b.title || "", "ru");
  });
  if (albumDir.value === "desc") list.reverse();
  return list;
});
const latestAlbumId = computed(() => {
  const list = artist.value?.albums ?? [];
  if (!list.length) return null;
  let best = list[0];
  for (const al of list) {
    if ((al.year || 0) > (best.year || 0)) best = al;
  }
  return best.id;
});

function onScroll(info: { verticalPosition: number }) {
  const y = info.verticalPosition;
  if (!headerCollapsed.value && y > 220) headerCollapsed.value = true;
  else if (headerCollapsed.value && y < 80) headerCollapsed.value = false;
}
const isAiArtistPage = computed(() => isAiArtist(artist.value?.id ?? null));
watch(
  () => artist.value?.id,
  (id) => {
    if (id) ensureAiArtists([id]);
  },
);

function openLink(url: string) {
  void api.openExternal(url);
}

function copyLink() {
  void copyText(artistUrl(props.id), "Ссылка на артиста скопирована");
}

function copyTitle() {
  const name = artist.value?.name;
  if (name) void copyText(name, "Имя артиста скопировано");
}

const socialTitles: Record<string, string> = {
  vk: "ВКонтакте",
  telegram: "Telegram",
  instagram: "Instagram",
  youtube: "YouTube",
  twitter: "X",
  tiktok: "TikTok",
  facebook: "Facebook",
  soundcloud: "SoundCloud",
  spotify: "Spotify",
  apple: "Apple Music",
  bandcamp: "Bandcamp",
  twitch: "Twitch",
  dzen: "Дзен",
  ok: "Одноклассники",
};

function hostOf(href: string): string {
  try {
    return new URL(href).hostname.replace(/^www\./, "");
  } catch {
    return href;
  }
}

function linkLabel(link: ArtistLink): string {
  const network = (link.network || "").toLowerCase();
  if (network && socialTitles[network]) return socialTitles[network];
  const title = (link.title || "").trim();
  if (title && !/^https?:\/\//i.test(title)) return title;
  return hostOf(link.href);
}

const socialIcons: Record<string, string> = {
  vk: "simple-icons:vk",
  telegram: "simple-icons:telegram",
  instagram: "simple-icons:instagram",
  youtube: "simple-icons:youtube",
  twitter: "simple-icons:x",
  x: "simple-icons:x",
  tiktok: "simple-icons:tiktok",
  facebook: "simple-icons:facebook",
  soundcloud: "simple-icons:soundcloud",
  spotify: "simple-icons:spotify",
  apple: "ph:globe",
  itunes: "ph:globe",
  bandcamp: "simple-icons:bandcamp",
  twitch: "simple-icons:twitch",
  dzen: "ph:sparkle",
  zen: "ph:sparkle",
  ok: "simple-icons:odnoklassniki",
  odnoklassniki: "simple-icons:odnoklassniki",
  discord: "simple-icons:discord",
};

const hostIcons: Array<[string, string]> = [
  ["vk.com", "simple-icons:vk"],
  ["vk.ru", "simple-icons:vk"],
  ["t.me", "simple-icons:telegram"],
  ["telegram", "simple-icons:telegram"],
  ["instagram", "simple-icons:instagram"],
  ["youtube", "simple-icons:youtube"],
  ["youtu.be", "simple-icons:youtube"],
  ["twitter", "simple-icons:x"],
  ["x.com", "simple-icons:x"],
  ["tiktok", "simple-icons:tiktok"],
  ["facebook", "simple-icons:facebook"],
  ["fb.com", "simple-icons:facebook"],
  ["soundcloud", "simple-icons:soundcloud"],
  ["spotify", "simple-icons:spotify"],
  ["apple", "ph:globe"],
  ["bandcamp", "simple-icons:bandcamp"],
  ["twitch", "simple-icons:twitch"],
  ["dzen.ru", "ph:sparkle"],
  ["zen.yandex", "ph:sparkle"],
  ["ok.ru", "simple-icons:odnoklassniki"],
  ["discord", "simple-icons:discord"],
];

function iconForLink(link: { network?: string; href: string }): string {
  const network = (link.network || "").toLowerCase();
  if (network && socialIcons[network]) return socialIcons[network]!;
  const host = hostOf(link.href).toLowerCase();
  const hit = hostIcons.find(([needle]) => host.includes(needle));
  return hit ? hit[1] : "ph:globe";
}

const normalizedLinks = computed(() => {
  const list = artist.value?.links ?? [];
  const seen = new Set<string>();
  return list
    .filter((link) => {
      if (!link.href || seen.has(link.href)) return false;
      seen.add(link.href);
      return true;
    })
    .map((link) => ({
      href: link.href,
      title: linkLabel(link),
      network: (link.network || "").toLowerCase(),
      social:
        (link.kind || "").toLowerCase() === "social" || Boolean(link.network),
    }));
});

const officialLinks = computed(() =>
  normalizedLinks.value.filter((link) => !link.social),
);
const socialLinks = computed(() =>
  normalizedLinks.value.filter((link) => link.social),
);

const coverImages = computed<string[]>(() => {
  const list = artist.value?.covers ?? [];
  if (list.length) return list;
  return artist.value?.cover_url ? [artist.value.cover_url] : [];
});

function openViewer() {
  if (coverImages.value.length) viewerOpen.value = true;
}

function playPopular(index: number) {
  if (popular.value.length) void player.playQueue(popular.value, index);
}

function openAllTracks() {
  void router.push(`/artist/${props.id}/tracks`);
}

function formatCount(value: number): string {
  return value.toLocaleString("ru-RU");
}

function shufflePlay() {
  if (!popular.value.length) return;
  void player.playQueue(popular.value, 0).then(() => {
    if (!player.shuffle) player.toggleShuffle();
  });
}

function enqueuePopular() {
  if (!popular.value.length) return;
  popular.value.forEach((track) => player.enqueue(track));
  Notify.create({ message: `В очередь добавлено: ${popular.value.length}` });
}

function playArtistWave() {
  if (!artist.value) return;
  void player.waveByArtist({ id: props.id, name: artist.value.name });
  void router.push("/wave");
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

async function load() {
  concerts.value = [];
  showAllConcerts.value = false;
  void loadConcerts();
  const key = `artist.media.${props.id}`;
  headerCollapsed.value = false;
  const cached = readCache<ArtistPage>(key);
  artist.value = cached ?? null;
  loading.value = !cached;

  if (cached) recordArtistStats(cached);

  await swr<ArtistPage>(key, () => api.artist(props.id), {
    onData: (data) => {
      artist.value = data;
      recordArtistStats(data);
    },
    onSettled: () => {
      loading.value = false;
    },
  });
}

watch(() => props.id, load);
onMounted(load);
</script>
