<template>
  <q-page
    class="flex flex-col h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] !min-h-0 !p-0 !overflow-hidden"
  >
    <q-scroll-area class="flex-auto min-h-0">
      <div
        class="pt-[var(--page-top-gap)] px-[var(--page-padding,40px)] pb-[46px]"
        :style="{
          background: `linear-gradient(to bottom, color-mix(in srgb, ${coverTint || 'var(--bg)'} 12%, var(--bg)), var(--bg) min(42vh, 350px))`,
        }"
      >
        <div v-if="loading" class="flex items-center justify-center h-[300px]">
          <q-spinner size="26px" color="primary" />
        </div>

        <template v-else-if="album">
          <div
            class="flex items-end gap-[calc(var(--space)+12px)] min-w-0 max-[1360px]:gap-[20px] max-[1024px]:gap-4"
          >
            <div
              class="!rounded-[var(--art-radius)] size-[min(calc(var(--card-size)+28px),17vw,27vh)] rounded-[var(--radius)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block"
            >
              <img
                loading="lazy"
                decoding="async"
                v-if="album.cover_url"
                :src="album.cover_url"
              />
              <Icon
                v-else
                name="ph:images"
                :size="42"
                class="text-[color:var(--fg-faint)]"
              />
            </div>

            <div
              class="flex-1 min-w-0 pb-[4px] max-[1024px]:w-full max-[1024px]:pb-0"
            >
              <div class="text-[10px] uppercase tracking-[0.15em] text-[color:var(--fg-dim)]">Альбом</div>
              <div
                v-copyable
                class="text-[length:var(--release-title)] leading-[1.05] font-semibold tracking-[-0.045em] mt-[6px] mx-0 mb-[10px] break-words max-[1024px]:mt-[4px] max-[1024px]:mx-0 max-[1024px]:mb-[8px]"
              >
                {{ album.title }}
              </div>
              <div
                class="flex items-baseline flex-wrap gap-y-[0] gap-x-[6px] text-[13px] text-[color:var(--fg-dim)] min-w-0 max-[760px]:text-[12px] [&>span]:whitespace-nowrap"
              >
                <ArtistsLine :artists="album.artists" :limit="3" />
                <button class="mt-2 text-xs" @click="toggleDislike(props.id, album.title)">
                  {{ disliked[props.id] ? "Убрать из непонравившихся" : "Не нравится альбом" }}
                </button>
                <span v-if="album.year" class="text-[color:var(--fg-faint)]">
                  · {{ album.year }}</span
                >
                <span v-if="album.genre" class="text-[color:var(--fg-faint)]">
                  · {{ album.genre }}</span
                >
                <span class="text-[color:var(--fg-faint)]">
                  · {{ plural(album.tracks.length, "трек", "трека", "треков") }}
                </span>
              </div>

              <div
                class="flex items-center gap-[8px] flex-wrap mt-[22px] max-[1180px]:gap-[7px] max-[1180px]:mt-[16px] max-[1024px]:mt-[14px] [&_.btn]:whitespace-nowrap [&_.btn-solid]:whitespace-nowrap max-[760px]:[&_.btn_span]:hidden max-[760px]:[&_.btn-solid_span]:hidden max-[760px]:[&_.btn]:px-[12px] max-[760px]:[&_.btn-solid]:px-[12px]"
              >
                <button
                  class="inline-flex h-8 items-center justify-center px-4 py-0 border-0 rounded-[var(--radius-control)] !bg-[var(--accent)] text-[color:var(--on-accent)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none transition-opacity duration-[120ms] ease-[ease] hover:opacity-[0.85] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!album.tracks.length"
                  @click="playFrom(0)"
                >
                  <Icon name="ph:play-fill" :size="15" />
                  <span>Слушать</span>
                </button>

                <button
                  class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!album.tracks.length"
                  @click="shufflePlay"
                >
                  <Icon name="ph:shuffle" :size="15" />
                  <span>Перемешать</span>
                </button>

                <button
                  class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  @click="playAlbumWave"
                >
                  <Icon name="ph:waves" :size="15" />
                  <span>Волна по альбому</span>
                </button>

                <TrailerButton
                  kind="album"
                  :id="album.id"
                  heading="Трейлер альбома"
                  :subtitle="album.title"
                  :cover="album.cover_url"
                  :play-full="() => playFrom(0)"
                />

                <button
                  class="flex w-[30px] h-[30px] items-center justify-center p-0 border-0 rounded-[var(--radius-control)] appearance-none text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default"
                  :class="{ '!text-[color:var(--accent)]': albumLiked }"
                  type="button"
                  :title="
                    albumLiked
                      ? 'Убрать альбом из коллекции'
                      : 'Сохранить альбом в коллекцию'
                  "
                  @click="toggleAlbumLike"
                >
                  <Icon
                    :name="
                      albumLiked ? 'ph:heart-fill' : 'ph:heart'
                    "
                    :size="18"
                  />
                </button>

                <button
                  class="flex w-[30px] h-[30px] items-center justify-center p-0 border-0 rounded-[var(--radius-control)] appearance-none text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default"
                  type="button"
                  title="Ещё"
                >
                  <Icon name="ph:dots-three-bold" :size="18" />
                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                    class="select-none bg-[var(--surface-2)] border border-solid border-[var(--line)] !rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                    anchor="bottom left"
                    self="top left"
                  >
                    <div
                      class="p-[4px] max-w-[260px] overflow-x-hidden select-none min-w-[226px]"
                    >
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        :class="{
                          'opacity-[0.4] pointer-events-none':
                            !album.tracks.length,
                        }"
                        v-close-popup
                        @click="enqueueAll"
                      >
                        <Icon name="ph:plus-circle" :size="17" />
                        <span>Добавить в конец очереди</span>
                      </div>
                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        :class="{
                          'opacity-[0.4] pointer-events-none':
                            !album.tracks.length,
                        }"
                      >
                        <Icon name="ph:list-plus" :size="17" />
                        <span>Перенести все треки в плейлист</span>
                        <Icon
                          name="ph:caret-right"
                          :size="15"
                          class="text-[color:var(--fg-faint)]"
                        />
                        <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                          class="select-none bg-[var(--surface-2)] border border-solid border-[var(--line)] !rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                          anchor="top end"
                          self="top start"
                        >
                          <div
                            class="p-[4px] max-w-[260px] overflow-x-hidden select-none min-w-[200px]"
                          >
                            <div
                              v-if="!library.playlists.length"
                              class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis opacity-[0.4] pointer-events-none"
                            >
                              <span>Нет плейлистов</span>
                            </div>
                            <div
                              v-for="playlist in library.playlists"
                              :key="playlist.kind"
                              class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                              v-close-popup
                              @click="moveAllTo(playlist.kind)"
                            >
                              <div
                                class="!rounded-[var(--art-radius)] w-[26px] h-[26px] rounded-[calc(var(--radius)*0.5)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:block [&_img]:w-full [&_img]:h-full [&_img]:object-cover"
                              >
                                <img
                                  v-if="playlist.cover_url"
                                  :src="playlist.cover_url"
                                  loading="lazy"
                                  decoding="async"
                                />
                                <Icon
                                  v-else
                                  name="ph:playlist"
                                  :size="14"
                                  class="text-[color:var(--fg-faint)]"
                                />
                              </div>
                              <span class="truncate">{{ playlist.title }}</span>
                            </div>
                          </div>
                        </q-menu>
                      </div>

                      <div class="h-[1px] mx-[6px] my-[4px] bg-[var(--line)]" />

                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="copyTitle"
                      >
                        <Icon name="ph:copy" :size="17" />
                        <span>Скопировать название</span>
                      </div>

                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="copyLink"
                      >
                        <Icon name="ph:share-network" :size="17" />
                        <span>Скопировать ссылку</span>
                      </div>

                      <div
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        :class="{
                          'opacity-[0.4] pointer-events-none': !firstArtistId,
                        }"
                        v-close-popup
                        @click="openArtist"
                      >
                        <Icon name="ph:microphone-stage" :size="17" />
                        <span>Перейти к исполнителю</span>
                      </div>
                    </div>
                  </q-menu>
                </button>
              </div>
            </div>
          </div>

          <PanelTransition>
            <div
              v-if="selectedIds.length"
              class="fixed bottom-[calc(var(--player-height)+16px)] left-1/2 z-[850] flex -translate-x-1/2 flex-wrap items-center gap-3 max-w-[min(760px,calc(100vw-24px))] px-4 py-3 rounded-[var(--radius-panel)] bg-[var(--surface-2)] border border-solid border-[var(--line)] shadow-[var(--elev-2)]"
            >
              <button
                class="flex w-[16px] h-[16px] flex-none items-center justify-center border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.4167)] bg-[var(--surface-2)] text-[color:#fff] [transition:background_0.12s_ease,border-color_0.12s_ease]"
                :class="{
                  'border-[color:var(--accent)] bg-[var(--accent)]': allSelected,
                }"
                type="button"
                title="Выбрать все"
                @click="toggleSelectAll"
              >
                <Icon v-if="allSelected" name="ph:check" :size="13" />
              </button>

              <div
                class="text-[color:var(--fg)] whitespace-nowrap text-[calc(12px*var(--text-scale,1))] font-semibold"
              >
                {{ plural(selectedIds.length, "трек", "трека", "треков") }}
              </div>

              <div class="flex items-center gap-[8px] flex-wrap ml-[4px]">
                <button
                  class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!selectedIds.length"
                  @click="playSelected"
                >
                  <Icon name="ph:play-fill" :size="14" />
                  <span>Слушать</span>
                </button>

                <button
                  class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!selectedIds.length"
                  @click="enqueueSelected"
                >
                  <Icon name="ph:plus-circle" :size="14" />
                  <span>В очередь</span>
                </button>

                <button
                  class="inline-flex h-8 items-center justify-center px-3.5 py-0 border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[7px] select-none whitespace-nowrap transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default disabled:opacity-[0.45] disabled:pointer-events-none"
                  type="button"
                  :disabled="!selectedIds.length"
                >
                  <Icon name="ph:list-plus" :size="14" />
                  <span>В плейлист</span>
                  <q-menu transition-show="fade" transition-hide="fade" :transition-duration="180"
                    class="select-none bg-[var(--surface-2)] border border-solid border-[var(--line)] !rounded-[var(--radius)] overflow-x-hidden max-w-[268px] shadow-[var(--elev-1)]"
                    anchor="bottom start"
                    self="top start"
                  >
                    <div
                      class="p-[4px] min-w-[178px] max-w-[260px] overflow-x-hidden select-none"
                    >
                      <div
                        v-if="!library.playlists.length"
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis opacity-[0.4] pointer-events-none"
                      >
                        <span>Нет плейлистов</span>
                      </div>
                      <div
                        v-for="playlist in library.playlists"
                        :key="playlist.kind"
                        class="flex items-center gap-[8px] h-8 px-2.5 py-0 rounded-[var(--radius-control)] text-[calc(12px*var(--text-scale,1))] leading-none text-[color:var(--fg-dim)] cursor-pointer whitespace-nowrap select-none transition-[background,color] duration-[100ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] [&_svg]:w-[15px] [&_svg]:h-[15px] [&_svg]:text-[color:var(--fg-faint)] [&_svg]:flex-none [&_svg]:[transition:color_0.1s_ease] [&:hover_svg]:text-[color:var(--fg)] [&_span]:min-w-0 [&_span]:overflow-hidden [&_span]:text-ellipsis"
                        v-close-popup
                        @click="addSelectedTo(playlist.kind)"
                      >
                        <div
                          class="!rounded-[var(--art-radius)] w-[26px] h-[26px] rounded-[calc(var(--radius)*0.5)] flex-none overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:block [&_img]:w-full [&_img]:h-full [&_img]:object-cover"
                        >
                          <img
                            v-if="playlist.cover_url"
                            :src="playlist.cover_url"
                            loading="lazy"
                            decoding="async"
                          />
                          <Icon
                            v-else
                            name="ph:playlist"
                            :size="14"
                            class="text-[color:var(--fg-faint)]"
                          />
                        </div>
                        <span class="truncate">{{ playlist.title }}</span>
                      </div>
                    </div>
                  </q-menu>
                </button>

                <button
                  class="flex w-[27px] h-[27px] items-center justify-center p-0 border-0 rounded-[var(--radius-control)] appearance-none text-[color:var(--fg-faint)] cursor-pointer select-none transition-[background,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)] disabled:cursor-default"
                  type="button"
                  title="Снять выделение"
                  @click="clearSelection"
                >
                  <Icon name="ph:x" :size="15" />
                </button>
              </div>
            </div>
          </PanelTransition>

          <div
            class="flex items-center gap-[14px] h-[32px] px-[12px] py-0 text-[10px] font-medium tracking-[0.12em] uppercase text-[color:var(--fg-dim)] border-0 border-b border-solid border-[var(--line)] mt-10"
          >
            <div class="w-[20px] text-center">#</div>
            <div class="min-w-0 flex-1">Название</div>
            <div class="w-[40px] text-right">Время</div>
          </div>

          <LazyTracks v-slot="{ item, index }" :items="album.tracks">
            <TrackRow
              :track="item"
              :index="index"
              :show-cover="false"
              :show-album="false"
              :selectable="true"
              :selected="selectedIds.includes(item.id)"
              @play="playFrom(index)"
              @toggle-select="toggleRow(item.id, $event)"
            />
          </LazyTracks>
        </template>

        <div
          v-else
          class="text-[color:var(--fg-dim)] text-[calc(13px*var(--text-scale,1))]"
        >
          Не удалось загрузить альбом
        </div>
      </div>
    </q-scroll-area>
  </q-page>
</template>

<script setup lang="ts">
import PanelTransition from "@/components/common/PanelTransition.vue";
import ArtistsLine from "@/components/common/ArtistsLine.vue";
import TrailerButton from "@/components/common/TrailerButton.vue";
import { computed, onMounted, ref, watch } from "vue";
import { Notify } from "quasar";
import { useRouter } from "vue-router";
import LazyTracks from "@/components/common/LazyTracks.vue";
import TrackRow from "@/components/common/TrackRow.vue";
import { api } from "@/api/client";
import type { AlbumPage } from "@/api/types";
import { plural } from "@/lib/format";
import { readCache, swr } from "@/lib/cache";
import { artworkTint, cachedPalette } from "@/lib/artworkPalette";
import { copyText } from "@/lib/clipboard";
import { vCopyable } from "@/lib/copyable";
import { albumUrl } from "@/lib/links";
import { useLibraryStore } from "@/stores/library";
import { usePlayerStore } from "@/stores/player/index";

const props = defineProps<{ id: string }>();

const router = useRouter();
const player = usePlayerStore();
const library = useLibraryStore();

const album = ref<AlbumPage | null>(null);
const loading = ref(false);
const selectedIds = ref<string[]>([]);
const lastPicked = ref<string | null>(null);

import { useDislikedAlbums } from "@/lib/dislikedAlbums";
const { albums: disliked, toggle: toggleDislike } = useDislikedAlbums();
const albumLiked = computed(() => library.albumLiked(props.id));

const coverTint = ref<string | null>(null);
let tintToken = 0;

async function loadCoverTint(url: string | null | undefined) {
  const token = ++tintToken;
  coverTint.value = cachedPalette(url)?.[0] ?? null;
  if (!url) return;
  const tint = await artworkTint(url);
  if (token === tintToken) coverTint.value = tint;
}

watch(
  () => album.value?.cover_url,
  (url) => {
    void loadCoverTint(url);
  },
  { immediate: true },
);

const allSelected = computed(() => {
  const tracks = album.value?.tracks || [];
  return (
    tracks.length > 0 &&
    tracks.every((track) => selectedIds.value.includes(track.id))
  );
});

const selectedTracks = computed(() =>
  (album.value?.tracks || []).filter((track) =>
    selectedIds.value.includes(track.id),
  ),
);

function toggleAlbumLike() {
  if (album.value) library.toggleAlbumLike(album.value);
}

function clearSelection() {
  selectedIds.value = [];
  lastPicked.value = null;
}

function toggleRow(id: string, event?: MouseEvent) {
  const ids = (album.value?.tracks || []).map((track) => track.id);

  if (event?.shiftKey && lastPicked.value) {
    const from = ids.indexOf(lastPicked.value);
    const to = ids.indexOf(id);
    if (from >= 0 && to >= 0) {
      const range = ids.slice(Math.min(from, to), Math.max(from, to) + 1);
      selectedIds.value = [...new Set([...selectedIds.value, ...range])];
      return;
    }
  }

  selectedIds.value = selectedIds.value.includes(id)
    ? selectedIds.value.filter((item) => item !== id)
    : [...selectedIds.value, id];
  lastPicked.value = id;
}

function toggleSelectAll() {
  selectedIds.value = allSelected.value
    ? []
    : (album.value?.tracks || []).map((track) => track.id);
}

function playSelected() {
  const list = selectedTracks.value;
  if (list.length) void player.playQueue(list, 0);
}

function enqueueSelected() {
  const list = selectedTracks.value;
  if (!list.length) return;
  list.forEach((track) => player.enqueue(track));
  Notify.create({ message: `В очередь добавлено: ${list.length}` });
}

async function addSelectedTo(kind: number | string) {
  const list = selectedTracks.value;
  if (!list.length) return;
  await library.addTracksToPlaylist(Number(kind), list);
}

async function moveAllTo(kind: number | string) {
  const tracks = album.value?.tracks || [];
  if (!tracks.length) return;
  await library.addTracksToPlaylist(Number(kind), tracks);
}

function playFrom(i: number) {
  const tracks = album.value?.tracks || [];
  if (!tracks.length) return;
  void player.playQueue(tracks, i);
}

const firstArtistId = computed(() => album.value?.artists?.[0]?.id ?? "");

function enqueueAll() {
  const tracks = album.value?.tracks || [];
  if (!tracks.length) return;
  tracks.forEach((track) => player.enqueue(track));
  Notify.create({ message: `В очередь добавлено: ${tracks.length}` });
}

function playAlbumWave() {
  if (!album.value) return;
  void player.waveByAlbum({ id: props.id, title: album.value.title });
  void router.push("/wave");
}

function openArtist() {
  if (firstArtistId.value) void router.push(`/artist/${firstArtistId.value}`);
}

function copyLink() {
  void copyText(albumUrl(props.id), "Ссылка на альбом скопирована");
}

function copyTitle() {
  const title = album.value?.title;
  if (title) void copyText(title, "Название альбома скопировано");
}

function shufflePlay() {
  const tracks = album.value?.tracks || [];
  if (!tracks.length) return;
  void player.playQueue(tracks, 0).then(() => {
    if (!player.shuffle) player.toggleShuffle();
  });
}

async function load() {
  const key = `album.${props.id}`;
  const cached = readCache<AlbumPage>(key);
  album.value = cached ?? null;
  loading.value = !cached;

  await swr<AlbumPage>(key, () => api.album(props.id), {
    onData: (data) => {
      album.value = data;
    },
    onSettled: () => {
      loading.value = false;
    },
  });
}

watch(() => props.id, load);
onMounted(load);
</script>
