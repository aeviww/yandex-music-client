<template>
  <div class="flex h-[calc(100dvh_-_var(--header-space)_-_var(--player-height)_-_1px)] flex-col p-0 !min-h-0 !overflow-hidden">
    <div
      class="min-h-0 flex-auto overflow-y-auto overscroll-contain"
      @scroll.passive="hideTip"
    >
      <div class="flex flex-col gap-[22px] pt-[var(--page-top-gap)] px-[var(--page-padding)] pb-[44px]">
        <!-- Header -->
        <div class="flex items-end justify-between gap-[16px] flex-wrap">
          <div class="min-w-0">
            <div class="text-[length:var(--page-title)] font-semibold tracking-[-0.045em] leading-[1.12]">
              Статистика
            </div>
            <p class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))] mt-[6px] m-0">
              {{ headerSubtitle }}
            </p>
          </div>

          <div class="flex items-center gap-[8px] flex-wrap">
            <div
              v-if="active === 'summary'"
              class="flex flex-none gap-[2px] p-[3px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[color-mix(in_srgb,var(--fg)_5%,transparent)]"
            >
              <button
                v-for="p in periods"
                :key="p.id"
                class="min-h-[26px] px-[11px] py-[4px] border-0 rounded-[calc(var(--radius)*0.5)] bg-transparent text-[color:var(--fg-dim)] text-[calc(12px*var(--text-scale,1))] whitespace-nowrap cursor-pointer transition-[background,color] duration-[120ms] ease-[ease] hover:text-[color:var(--fg)]"
                :class="{ 'bg-[var(--hover)] text-[color:var(--fg)] font-semibold': period === p.id }"
                type="button"
                @click="selectPeriod(p.id)"
              >
                {{ p.label }}
              </button>
            </div>

            <button
              class="inline-flex h-8 items-center justify-center px-[11px] border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[5px] bg-transparent transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
              type="button"
              title="Экспорт истории в JSON"
              @click="exportStats"
            >
              <Icon name="ph:download-simple" :size="14" />
              <span class="max-[1080px]:hidden">Экспорт</span>
            </button>

            <button
              class="inline-flex h-8 items-center justify-center px-[11px] border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-dim)] cursor-pointer text-[calc(12px*var(--text-scale,1))] font-medium gap-[5px] bg-transparent transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
              type="button"
              title="Импорт истории из JSON"
              @click="triggerImport"
            >
              <Icon name="ph:upload-simple" :size="14" />
              <span class="max-[1080px]:hidden">Импорт</span>
            </button>
            <input
              ref="fileInput"
              type="file"
              accept="application/json,.json"
              class="hidden"
              @change="onImportFile"
            />

            <button
              class="inline-flex h-8 w-8 items-center justify-center border border-solid border-[color:var(--line)] rounded-[var(--radius-control)] text-[color:var(--fg-faint)] cursor-pointer bg-transparent transition-[background,border-color,color] duration-[120ms] ease-[ease] hover:bg-[color-mix(in_srgb,#ff5a6e_14%,transparent)] hover:text-[#ff7888] hover:border-[color-mix(in_srgb,#ff5a6e_35%,transparent)]"
              type="button"
              title="Очистить историю"
              @click="clear"
            >
              <Icon name="ph:trash" :size="14" />
            </button>
          </div>
        </div>

        <nav class="border-0 flex gap-6 border-b border-solid border-[color:var(--line)]">
          <router-link
            v-for="tab in tabs"
            :key="tab.id"
            :to="tab.id === 'history' ? '/stats?view=history' : '/stats'"
            class="border-0 border-b-2 border-solid pb-3 font-medium transition-colors"
            :class="active === tab.id ? 'border-[color:var(--accent)] !text-[color:var(--fg)]' : 'border-transparent !text-[color:var(--fg-dim)]'"
          >
            {{ tab.label }}
          </router-link>
        </nav>

        <div
          v-if="stats.storageError"
          class="flex items-center gap-[8px] px-[14px] py-[10px] rounded-[var(--radius-control)] border border-solid border-[color-mix(in_srgb,#ff5a6e_40%,transparent)] bg-[color-mix(in_srgb,#ff5a6e_10%,transparent)] text-[calc(12px*var(--text-scale,1))] text-[#ff9aa6]"
        >
          <Icon name="ph:warning" :size="16" />
          <span>{{ stats.storageError }}</span>
        </div>

        <!-- Full History Tab (?view=history) -->
        <section v-if="active === 'history'" class="flex flex-col gap-[12px] [contain:layout_style]">
          <div class="flex items-center justify-between gap-[12px] flex-wrap">
            <span class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">
              {{ historySummary }}
            </span>
            <input
              v-model="historyQuery"
              type="search"
              placeholder="Поиск по истории..."
              class="h-[32px] w-[240px] max-w-full px-[11px] rounded-[var(--radius-control)] border border-solid border-[color:var(--line)] bg-[var(--surface)] text-[color:var(--fg)] text-[12px] outline-none placeholder:text-[color:var(--fg-faint)] focus:border-[color-mix(in_srgb,var(--accent)_55%,transparent)]"
            />
          </div>

          <div v-if="!historyEntries.length" class="py-10 text-[color:var(--fg-dim)]">
            {{ debouncedQuery.trim() ? 'Ничего не найдено.' : 'Записей прослушиваний пока нет.' }}
          </div>

          <div v-else class="flex flex-col">
            <template v-for="(item, index) in historyEntries" :key="item.sid">
              <h3
                v-if="!index || historyEntries[index - 1]!.date !== item.date"
                class="mb-2 mt-5 first:mt-1 text-sm font-medium leading-tight text-[color:var(--fg-dim)]"
              >
                {{ item.date }}
              </h3>
              <button
                type="button"
                class="group flex h-[var(--track-height)] w-full cursor-pointer items-center gap-4 rounded-[var(--radius-item)] border-0 bg-transparent px-3 text-left text-[color:var(--fg)] transition-colors hover:bg-[var(--surface)]"
                @click="playTrackById(item.tid)"
              >
                <time class="w-[40px] flex-none text-xs tabular-nums text-[color:var(--fg-dim)]">{{ item.time }}</time>
                <span class="relative grid size-9 flex-none place-items-center overflow-hidden rounded-[var(--art-radius)] bg-[var(--surface-2)]">
                  <img
                    v-if="item.cover"
                    :src="item.cover"
                    alt=""
                    loading="lazy"
                    decoding="async"
                    class="absolute inset-0 size-full object-cover group-hover:opacity-25"
                  />
                  <Icon
                    v-else
                    name="ph:music-note"
                    :size="14"
                    class="text-[color:var(--fg-faint)] group-hover:opacity-0"
                  />
                  <Icon name="ph:play-fill" :size="14" class="relative opacity-0 group-hover:opacity-100" />
                </span>
                <span class="min-w-0 flex-1 truncate font-medium">{{ item.title }}</span>
                <span class="w-1/3 truncate text-[color:var(--fg-dim)] max-[640px]:hidden">{{ item.artist }}</span>
                <span
                  class="flex-none px-[7px] py-[2px] rounded-full text-[10px] font-medium max-[760px]:hidden"
                  :class="item.finished ? 'bg-[color-mix(in_srgb,#5cd69a_15%,transparent)] text-[#6ee0a8]' : item.counted ? 'bg-[var(--surface-2)] text-[color:var(--fg-dim)]' : 'bg-[color-mix(in_srgb,var(--fg)_6%,transparent)] text-[color:var(--fg-faint)]'"
                >
                  {{ item.finished ? 'дослушан' : item.counted ? 'засчитан' : 'пропущен' }}
                </span>
                <span class="w-[56px] flex-none text-right text-xs tabular-nums text-[color:var(--fg-faint)]">
                  {{ formatDurationCompact(item.seconds) }}
                </span>
              </button>
            </template>

            <button
              v-if="hasMoreHistory"
              type="button"
              class="mt-3 py-[8px] border-0 bg-transparent text-[color:var(--fg-dim)] text-[12px] cursor-pointer rounded-[var(--radius-control)] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
              @click="historyLimit += 50"
            >
              Показать ещё
            </button>
          </div>
        </section>

        <!-- Summary Tab -->
        <template v-else>
          <!-- KPI cards -->
          <div class="border-0 grid gap-0 border-y border-solid border-[color:var(--line)] overflow-hidden [grid-template-columns:repeat(auto-fit,minmax(170px,1fr))] max-[900px]:[grid-template-columns:repeat(2,minmax(0,1fr))] [&>*:first-child]:border-l-0 max-[900px]:[&>*:nth-child(odd)]:border-l-0 max-[900px]:[&>*:nth-child(n+3)]:border-t max-[900px]:[&>*:nth-child(n+3)]:border-[color:var(--line)]">
            <div
              v-for="card in cards"
              :key="card.label"
              class="border-0 border-solid flex flex-col gap-[4px] pt-[14px] px-[18px] pb-[15px] border-l border-[var(--line)]"
            >
              <span class="text-[color:var(--fg-faint)] text-[11px] font-semibold tracking-[0.05em] uppercase">
                {{ card.label }}
              </span>
              <div class="flex items-baseline gap-[6px]">
                <div class="text-[22px] font-semibold tracking-[-0.025em] leading-[1.1] tabular-nums [&_small]:ml-[2px] [&_small]:text-[color:var(--fg-dim)] [&_small]:text-[12px] [&_small]:font-medium">
                  {{ card.value }}<small v-if="card.suffix">{{ card.suffix }}</small>
                </div>
                <span
                  v-if="card.delta !== null"
                  class="text-[11px] font-medium tabular-nums"
                  :class="card.delta >= 0 ? 'text-[#5cd69a]' : 'text-[#ff7e8c]'"
                >
                  {{ card.delta >= 0 ? '+' : '' }}{{ card.delta }}%
                </span>
              </div>
              <span class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))]">
                {{ card.hint }}
              </span>
            </div>
          </div>

          <!-- Main time series chart -->
          <section class="flex flex-col gap-[12px] [contain:layout_style]">
            <div class="flex items-center justify-between gap-[12px] flex-wrap">
              <div class="flex items-baseline gap-[12px] flex-wrap">
                <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                  {{ chartTitle }}
                </h2>
                <span v-if="hasChartData" class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">
                  пик {{ peakLabel }} · в среднем {{ avgActiveLabel }} / актив. день
                </span>
              </div>

              <div
                v-if="granularityOptions.length > 1"
                class="flex p-[2px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[var(--surface)] gap-[2px]"
              >
                <button
                  v-for="opt in granularityOptions"
                  :key="opt.id"
                  class="px-[9px] py-[3px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[11px] hover:text-[color:var(--fg)]"
                  :class="{ 'bg-[var(--hover)] text-[color:var(--fg)] font-medium': granularity === opt.id }"
                  type="button"
                  @click="granularity = opt.id"
                >
                  {{ opt.label }}
                </button>
              </div>
            </div>

            <div class="rounded-[var(--radius-card)] px-[16px] py-[14px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_65%,transparent)]">
              <div v-if="hasChartData" class="flex flex-col gap-[10px]">
                <!-- Bar mode for monthly granularity -->
                <div v-if="granularity === 'month'" class="flex h-[176px] gap-[12px]">
                  <div class="flex w-[46px] flex-none flex-col justify-between text-[color:var(--fg-faint)] text-[11px] text-right tabular-nums">
                    <span>{{ axisTopLabel }}</span>
                    <span>{{ axisMidLabel }}</span>
                    <span>0</span>
                  </div>
                  <div
                    class="relative flex min-w-0 flex-auto items-end gap-[6px] pt-[6px] border-0 border-b border-solid border-[color:var(--line)]"
                    @pointermove="onSeriesHover"
                    @pointerleave="hideTip"
                  >
                    <div
                      v-for="(row, idx) in series"
                      :key="row.key"
                      :data-idx="idx"
                      class="group relative flex h-full flex-1 flex-col justify-end items-center min-w-0"
                    >
                      <div
                        class="w-full max-w-[44px] rounded-t-[calc(var(--radius)*0.45)] pointer-events-none"
                        :class="row.seconds > 0 ? 'bg-[var(--accent)] opacity-[0.82] group-hover:opacity-[1]' : 'bg-[var(--hover)] opacity-[0.5]'"
                        :style="{ height: `${row.seconds > 0 ? Math.max(4, (row.seconds / chartPeak) * 100) : 2}%` }"
                      />
                    </div>
                  </div>
                </div>

                <!-- Smooth curve mode for day / week granularity -->
                <div v-else class="flex h-[176px] gap-[12px]">
                  <div class="flex w-[46px] flex-none flex-col justify-between text-[color:var(--fg-faint)] text-[11px] text-right tabular-nums">
                    <span>{{ axisTopLabel }}</span>
                    <span>{{ axisMidLabel }}</span>
                    <span>0</span>
                  </div>

                  <div
                    class="relative min-w-0 flex-auto"
                    @pointermove="onSeriesHover"
                    @pointerleave="hideTip"
                  >
                    <svg
                      class="block w-full h-full pointer-events-none"
                      :viewBox="`0 0 ${WIDTH} ${HEIGHT}`"
                      preserveAspectRatio="none"
                      aria-hidden="true"
                    >
                      <defs>
                        <linearGradient id="statsAreaFill" x1="0" y1="0" x2="0" y2="1">
                          <stop offset="0%" stop-color="var(--accent)" stop-opacity="0.34" />
                          <stop offset="100%" stop-color="var(--accent)" stop-opacity="0" />
                        </linearGradient>
                      </defs>

                      <line
                        v-for="line in gridLines"
                        :key="line"
                        class="stroke-[var(--line)] [stroke-width:1] [html[data-mode=light]_&]:stroke-[rgba(0,0,0,0.09)]"
                        x1="0"
                        :y1="line"
                        :x2="WIDTH"
                        :y2="line"
                        vector-effect="non-scaling-stroke"
                      />

                      <path :d="areaPath" fill="url(#statsAreaFill)" />
                      <path
                        class="fill-none stroke-[var(--accent)] [stroke-linecap:round] [stroke-linejoin:round] [stroke-width:2]"
                        :d="linePath"
                        vector-effect="non-scaling-stroke"
                      />
                    </svg>

                    <div class="absolute inset-0">
                      <div
                        v-for="(point, idx) in points"
                        :key="point.key"
                        :data-idx="idx"
                        class="group absolute top-0 bottom-0 [transform:translateX(-50%)]"
                        :style="{ left: `${point.x}%`, width: `${hoverBandWidth}%` }"
                      >
                        <span
                          class="absolute left-[50%] w-[9px] h-[9px] rounded-full opacity-[0] shadow-[0_0_0_3px_var(--surface)] pointer-events-none [transform:translate(-50%,-50%)] group-hover:opacity-[1]"
                          :class="point.seconds ? 'bg-[var(--accent)]' : 'bg-[var(--fg-faint)]'"
                          :style="{ top: `${point.top}%` }"
                        />
                      </div>
                    </div>
                  </div>
                </div>

                <!-- X axis labels -->
                <div
                  v-if="granularity === 'month'"
                  class="flex gap-[6px] pl-[58px] text-[color:var(--fg-faint)] text-[11px] text-center"
                >
                  <span v-for="row in series" :key="row.key" class="flex-1 truncate">
                    {{ row.label }}
                  </span>
                </div>
                <div
                  v-else
                  class="flex justify-between pl-[58px] text-[color:var(--fg-faint)] text-[11px]"
                >
                  <span v-for="tick in axisTicks" :key="tick.key">
                    {{ tick.label }}
                  </span>
                </div>
              </div>

              <div v-else class="flex min-h-[112px] flex-col items-center justify-center gap-[8px] text-center">
                <Icon name="ph:chart-bar" :size="22" class="text-[color:var(--fg-faint)]" />
                <span class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
                  Пока нечего показать за этот период.
                </span>
              </div>
            </div>
          </section>

          <!-- Top Tracks & Top Artists -->
          <div class="grid gap-[20px] [grid-template-columns:repeat(auto-fit,minmax(330px,1fr))] [contain:layout_style]">
            <!-- Top Tracks -->
            <section class="flex flex-col gap-[10px]">
              <div class="flex items-center justify-between gap-[10px] flex-wrap">
                <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                  Топ треков
                </h2>
                <div class="flex p-[2px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[var(--surface)] gap-[2px]">
                  <button
                    v-for="option in rankSorts"
                    :key="option.id"
                    class="px-[9px] py-[4px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[11px] hover:text-[color:var(--fg)]"
                    :class="{ 'bg-[var(--hover)] text-[color:var(--fg)] font-medium': trackSort === option.id }"
                    type="button"
                    @click="trackSort = option.id"
                  >
                    {{ option.label }}
                  </button>
                </div>
              </div>

              <div class="flex flex-col gap-[2px] p-[8px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
                <div v-if="!topTracks.length" class="flex min-h-[110px] flex-col items-center justify-center gap-[8px] text-center">
                  <Icon name="ph:music-note" :size="20" class="text-[color:var(--fg-faint)]" />
                  <span class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
                    Пока пусто — послушай что-нибудь.
                  </span>
                </div>

                <button
                  v-for="(row, i) in topTracks"
                  :key="row.key"
                  type="button"
                  class="flex w-full items-center gap-[11px] px-[9px] py-[7px] border-0 bg-transparent text-left text-[color:var(--fg)] cursor-pointer rounded-[var(--radius-item)] hover:bg-[var(--hover)]"
                  @click="playTrackById(row.key)"
                >
                  <span class="w-[20px] flex-none text-[color:var(--fg-faint)] text-[12px] tabular-nums text-right" :class="{ '!text-[color:var(--accent)] font-bold': i < 3 }">
                    {{ i + 1 }}
                  </span>
                  <div class="w-[36px] h-[36px] flex-none rounded-[var(--art-radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
                    <img v-if="row.cover" :src="row.cover" loading="lazy" decoding="async" />
                    <Icon v-else name="ph:music-note" :size="14" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div class="flex min-w-0 flex-auto flex-col gap-[2px]">
                    <div class="truncate text-[calc(13px*var(--text-scale,1))]">{{ row.label }}</div>
                    <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">{{ row.sub }}</div>
                  </div>
                  <span class="flex-none px-[9px] py-[3px] rounded-full bg-[var(--surface-2)] text-[color:var(--fg-dim)] text-[11px] tabular-nums whitespace-nowrap">
                    {{ formatRankValue(row, trackSort) }}
                  </span>
                </button>

                <button
                  v-if="hasMoreTracks"
                  type="button"
                  class="mt-[4px] py-[7px] border-0 bg-transparent text-[color:var(--fg-dim)] text-[12px] cursor-pointer rounded-[var(--radius-control)] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                  @click="trackLimit = trackLimit < 25 ? 25 : 50"
                >
                  Показать больше
                </button>
              </div>
            </section>

            <!-- Top Artists -->
            <section class="flex flex-col gap-[10px]">
              <div class="flex items-center justify-between gap-[8px] flex-wrap">
                <div class="flex items-center gap-[10px]">
                  <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                    Топ исполнителей
                  </h2>
                  <button
                    type="button"
                    class="px-[8px] py-[3px] border border-solid border-[color:var(--line)] rounded-full text-[11px] cursor-pointer"
                    :class="includeFeatures ? 'bg-[color-mix(in_srgb,var(--accent)_18%,transparent)] border-[color-mix(in_srgb,var(--accent)_40%,transparent)] text-[color:var(--fg)]' : 'bg-transparent text-[color:var(--fg-faint)]'"
                    title="Учитывать совместные треки (фиты) для каждого исполнителя"
                    @click="includeFeatures = !includeFeatures"
                  >
                    фиты {{ includeFeatures ? 'вкл' : 'выкл' }}
                  </button>
                </div>
                <div class="flex p-[2px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[var(--surface)] gap-[2px]">
                  <button
                    v-for="option in rankSorts"
                    :key="option.id"
                    class="px-[9px] py-[4px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[11px] hover:text-[color:var(--fg)]"
                    :class="{ 'bg-[var(--hover)] text-[color:var(--fg)] font-medium': artistSort === option.id }"
                    type="button"
                    @click="artistSort = option.id"
                  >
                    {{ option.label }}
                  </button>
                </div>
              </div>

              <div class="flex flex-col gap-[2px] p-[8px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
                <div v-if="!topArtists.length" class="flex min-h-[110px] flex-col items-center justify-center gap-[8px] text-center">
                  <Icon name="ph:microphone-stage" :size="20" class="text-[color:var(--fg-faint)]" />
                  <span class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
                    Пока пусто.
                  </span>
                </div>

                <button
                  v-for="(row, i) in topArtists"
                  :key="row.key"
                  type="button"
                  class="flex w-full items-center gap-[11px] px-[9px] py-[7px] border-0 bg-transparent text-left text-[color:var(--fg)] rounded-[var(--radius-item)]"
                  :class="row.artistId ? 'cursor-pointer hover:bg-[var(--hover)]' : 'cursor-default'"
                  @click="openArtist(row.artistId)"
                >
                  <span class="w-[20px] flex-none text-[color:var(--fg-faint)] text-[12px] tabular-nums text-right" :class="{ '!text-[color:var(--accent)] font-bold': i < 3 }">
                    {{ i + 1 }}
                  </span>
                  <div class="w-[36px] h-[36px] flex-none rounded-full overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
                    <img v-if="row.cover" :src="row.cover" loading="lazy" decoding="async" />
                    <Icon v-else name="ph:microphone-stage" :size="14" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div class="flex min-w-0 flex-auto flex-col gap-[5px]">
                    <div class="truncate text-[calc(13px*var(--text-scale,1))]">{{ row.label }}</div>
                    <div class="h-[4px] w-full rounded-[calc(var(--radius)*0.25)] bg-[var(--hover)] overflow-hidden [&>span]:block [&>span]:h-full [&>span]:rounded-[calc(var(--radius)*0.25)] [&>span]:bg-[var(--accent)] [&>span]:opacity-[0.85]">
                      <span :style="{ width: `${artistShare(row)}%` }" />
                    </div>
                  </div>
                  <span class="flex-none px-[9px] py-[3px] rounded-full bg-[var(--surface-2)] text-[color:var(--fg-dim)] text-[11px] tabular-nums whitespace-nowrap">
                    {{ formatRankValue(row, artistSort) }}
                  </span>
                </button>

                <button
                  v-if="hasMoreArtists"
                  type="button"
                  class="mt-[4px] py-[7px] border-0 bg-transparent text-[color:var(--fg-dim)] text-[12px] cursor-pointer rounded-[var(--radius-control)] hover:bg-[var(--hover)] hover:text-[color:var(--fg)]"
                  @click="artistLimit = artistLimit < 25 ? 25 : 50"
                >
                  Показать больше
                </button>
              </div>
            </section>
          </div>

          <!-- Top Albums & Hourly Activity -->
          <div class="grid gap-[20px] [grid-template-columns:repeat(auto-fit,minmax(330px,1fr))] [contain:layout_style]">
            <section class="flex flex-col gap-[10px]">
              <div class="flex items-center justify-between gap-[10px]">
                <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                  Топ альбомов
                </h2>
                <div class="flex p-[2px] border border-solid border-[color:var(--line)] rounded-[calc(var(--radius)*0.75)] bg-[var(--surface)] gap-[2px]">
                  <button
                    v-for="option in rankSorts"
                    :key="option.id"
                    class="px-[9px] py-[4px] border-0 rounded-[var(--radius-control)] bg-transparent text-[color:var(--fg-dim)] cursor-pointer text-[11px] hover:text-[color:var(--fg)]"
                    :class="{ 'bg-[var(--hover)] text-[color:var(--fg)] font-medium': albumSort === option.id }"
                    type="button"
                    @click="albumSort = option.id"
                  >
                    {{ option.label }}
                  </button>
                </div>
              </div>

              <div class="flex flex-col gap-[2px] p-[8px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
                <div v-if="!topAlbums.length" class="flex min-h-[110px] flex-col items-center justify-center gap-[8px] text-center">
                  <Icon name="ph:disc" :size="20" class="text-[color:var(--fg-faint)]" />
                  <span class="text-[color:var(--fg-faint)] text-[calc(13px*var(--text-scale,1))]">
                    Пока нет данных по альбомам.
                  </span>
                </div>

                <button
                  v-for="(row, i) in topAlbums"
                  :key="row.key"
                  type="button"
                  class="flex w-full items-center gap-[11px] px-[9px] py-[7px] border-0 bg-transparent text-left text-[color:var(--fg)] cursor-pointer rounded-[var(--radius-item)] hover:bg-[var(--hover)]"
                  @click="openAlbum(row.albumId)"
                >
                  <span class="w-[20px] flex-none text-[color:var(--fg-faint)] text-[12px] tabular-nums text-right" :class="{ '!text-[color:var(--accent)] font-bold': i < 3 }">
                    {{ i + 1 }}
                  </span>
                  <div class="w-[36px] h-[36px] flex-none rounded-[var(--art-radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover [&_img]:block">
                    <img v-if="row.cover" :src="row.cover" loading="lazy" decoding="async" />
                    <Icon v-else name="ph:disc" :size="14" class="text-[color:var(--fg-faint)]" />
                  </div>
                  <div class="flex min-w-0 flex-auto flex-col gap-[2px]">
                    <div class="truncate text-[calc(13px*var(--text-scale,1))]">{{ row.label }}</div>
                    <div class="text-[color:var(--fg-faint)] text-[calc(11px*var(--text-scale,1))] truncate">{{ row.sub }}</div>
                  </div>
                  <span class="flex-none px-[9px] py-[3px] rounded-full bg-[var(--surface-2)] text-[color:var(--fg-dim)] text-[11px] tabular-nums whitespace-nowrap">
                    {{ formatRankValue(row, albumSort) }}
                  </span>
                </button>
              </div>
            </section>

            <section class="flex flex-col gap-[10px]">
              <div class="flex items-baseline justify-between gap-[10px]">
                <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                  Активность по часам
                </h2>
                <span v-if="peakHour" class="text-[color:var(--fg-faint)] text-[calc(12px*var(--text-scale,1))]">
                  пик в {{ peakHour.label }} ({{ formatDurationCompact(peakHour.seconds) }})
                </span>
              </div>

              <div class="flex flex-col gap-[8px] p-[16px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
                <div
                  class="flex h-[156px] items-end gap-[4px] border-0 border-b border-solid border-[color:var(--line)] pt-[6px]"
                  @pointermove="onHourHover"
                  @pointerleave="hideTip"
                >
                  <div
                    v-for="(h, idx) in hourly"
                    :key="h.hour"
                    :data-idx="idx"
                    class="group relative flex h-full flex-1 flex-col justify-end items-center min-w-0"
                  >
                    <div
                      class="w-full rounded-t-[3px] pointer-events-none"
                      :class="h.seconds > 0 ? 'bg-[var(--accent)] opacity-[0.78] group-hover:opacity-[1]' : 'bg-[var(--hover)] opacity-[0.45]'"
                      :style="{ height: `${h.seconds > 0 ? Math.max(4, (h.seconds / hourlyPeak) * 100) : 2}%` }"
                    />
                  </div>
                </div>
                <div class="flex justify-between text-[color:var(--fg-faint)] text-[10px] tabular-nums">
                  <span>00</span>
                  <span>06</span>
                  <span>12</span>
                  <span>18</span>
                  <span>23</span>
                </div>
              </div>
            </section>
          </div>

          <!-- Year Heatmap (single delegated tooltip, 0 q-tooltip instances) -->
          <section class="flex flex-col gap-[10px] [contain:layout_style]">
            <div class="flex items-baseline justify-between gap-[12px] flex-wrap">
              <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                Календарь прослушиваний
              </h2>
              <div class="flex items-center gap-[6px] text-[11px] text-[color:var(--fg-faint)]">
                <span>меньше</span>
                <span class="w-[10px] h-[10px] rounded-[2px] bg-[var(--hover)]" />
                <span class="w-[10px] h-[10px] rounded-[2px]" style="background: color-mix(in srgb, var(--accent) 28%, transparent)" />
                <span class="w-[10px] h-[10px] rounded-[2px]" style="background: color-mix(in srgb, var(--accent) 52%, transparent)" />
                <span class="w-[10px] h-[10px] rounded-[2px]" style="background: color-mix(in srgb, var(--accent) 76%, transparent)" />
                <span class="w-[10px] h-[10px] rounded-[2px] bg-[var(--accent)]" />
                <span>больше</span>
              </div>
            </div>

            <div class="overflow-x-auto p-[14px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
              <div
                class="inline-flex gap-[3px]"
                @pointermove="onHeatmapHover"
                @pointerleave="hideTip"
              >
                <div
                  v-for="(week, wi) in heatmap"
                  :key="wi"
                  class="flex flex-col gap-[3px]"
                >
                  <div
                    v-for="(cell, di) in week"
                    :key="cell.day"
                    :data-w="cell.future ? undefined : wi"
                    :data-d="cell.future ? undefined : di"
                    class="w-[11px] h-[11px] rounded-[2px]"
                    :class="cell.future ? 'opacity-[0.18]' : 'hover:outline hover:outline-1 hover:outline-[var(--fg)]'"
                    :style="{ background: heatmapColor(cell.level) }"
                  />
                </div>
              </div>
            </div>
          </section>

          <!-- Recent History Preview -->
          <section class="flex flex-col gap-[10px] [contain:layout_style]">
            <div class="flex items-baseline justify-between gap-[12px] flex-wrap">
              <h2 class="m-0 text-[calc(15px*var(--text-scale,1))] font-semibold tracking-[-0.015em] leading-[1.2] font-[inherit]">
                Недавние прослушивания
              </h2>
              <router-link
                to="/stats?view=history"
                class="text-xs !text-[color:var(--fg-dim)] hover:!text-[color:var(--accent)]"
              >
                Вся история →
              </router-link>
            </div>

            <div class="flex flex-col gap-[2px] p-[8px] border border-solid border-[color:var(--line)] bg-[color-mix(in_srgb,var(--surface)_50%,transparent)] rounded-[var(--radius-card)]">
              <div v-if="!recentPreview.length" class="flex min-h-[84px] items-center justify-center text-[color:var(--fg-faint)] text-[13px]">
                Пока нет прослушиваний.
              </div>

              <button
                v-for="item in recentPreview"
                :key="item.sid"
                type="button"
                class="flex w-full items-center gap-[11px] px-[9px] py-[6px] border-0 bg-transparent text-left text-[color:var(--fg)] cursor-pointer rounded-[var(--radius-item)] hover:bg-[var(--hover)]"
                @click="playTrackById(item.tid)"
              >
                <div class="w-[32px] h-[32px] flex-none rounded-[var(--art-radius)] overflow-hidden bg-[var(--surface-2)] flex items-center justify-center [&_img]:w-full [&_img]:h-full [&_img]:object-cover">
                  <img v-if="item.cover" :src="item.cover" loading="lazy" decoding="async" />
                  <Icon v-else name="ph:music-note" :size="13" class="text-[color:var(--fg-faint)]" />
                </div>
                <div class="flex min-w-0 flex-auto flex-col gap-[1px]">
                  <div class="truncate text-[calc(13px*var(--text-scale,1))]">{{ item.title }}</div>
                  <div class="truncate text-[color:var(--fg-faint)] text-[11px]">{{ item.artist }}</div>
                </div>
                <span
                  class="flex-none px-[7px] py-[2px] rounded-full text-[10px] font-medium max-[760px]:hidden"
                  :class="item.finished ? 'bg-[color-mix(in_srgb,#5cd69a_15%,transparent)] text-[#6ee0a8]' : item.counted ? 'bg-[var(--surface-2)] text-[color:var(--fg-dim)]' : 'bg-[color-mix(in_srgb,var(--fg)_6%,transparent)] text-[color:var(--fg-faint)]'"
                >
                  {{ item.finished ? 'дослушан' : item.counted ? 'засчитан' : 'пропущен' }}
                </span>
                <span class="flex-none w-[62px] text-right text-[color:var(--fg-dim)] text-[11px] tabular-nums">
                  {{ formatDurationCompact(item.seconds) }}
                </span>
                <span class="flex-none w-[74px] text-right text-[color:var(--fg-faint)] text-[11px] tabular-nums max-[640px]:hidden">
                  {{ formatDateTimeShort(item.at) }}
                </span>
              </button>
            </div>
          </section>
        </template>
      </div>
    </div>

    <!-- Single shared lightweight tooltip for all charts & heatmap -->
    <div
      v-if="tip.visible"
      class="fixed z-[9999] pointer-events-none px-[10px] py-[7px] rounded-[var(--radius-control)] bg-[var(--surface-2)] border border-solid border-[color:var(--line)] shadow-[0_8px_24px_rgba(0,0,0,0.35)] text-[color:var(--fg)] text-[12px] leading-[1.35] whitespace-nowrap -translate-x-1/2 -translate-y-full"
      :style="{ left: `${tip.x}px`, top: `${tip.y}px` }"
    >
      <div class="font-semibold">{{ tip.title }}</div>
      <div class="text-[color:var(--fg-dim)]">{{ tip.line }}</div>
      <div v-if="tip.sub" class="text-[color:var(--fg-faint)] text-[11px]">{{ tip.sub }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { Notify } from "quasar";
import { api } from "@/api/client";
import { askConfirm } from "@/lib/dialogs";
import { plural } from "@/lib/format";
import {
  formatDateTimeShort,
  formatDurationCompact,
  formatHoursLabel,
  shortDayLabel,
  type RankRow,
  type RankSort,
  type SeriesGranularity,
  type StatsPeriod,
} from "@/lib/statsAnalytics";
import { usePlayerStore } from "@/stores/player";
import { useStatsStore } from "@/stores/stats";

type ChartPoint = {
  key: string;
  label: string;
  fullLabel: string;
  seconds: number;
  plays: number;
  topArtist: string;
  x: number;
  y: number;
  top: number;
};

const WIDTH = 100;
const HEIGHT = 40;
const PADDING = 3;

const route = useRoute();
const router = useRouter();
const player = usePlayerStore();
const stats = useStatsStore();

const tabs = [
  { id: "summary", label: "Обзор" },
  { id: "history", label: "История прослушиваний" },
];
const active = computed(() => (route.query.view === "history" ? "history" : "summary"));

const dayFmt = new Intl.DateTimeFormat("ru-RU", { dateStyle: "long" });
const dayLabelCache = new Map<string, string>();

function formatHistoryDate(ts: number): string {
  const d = new Date(ts);
  const key = `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`;
  let label = dayLabelCache.get(key);
  if (!label) {
    label = dayFmt.format(d);
    dayLabelCache.set(key, label);
  }
  return label;
}

function formatHistoryTime(ts: number): string {
  const d = new Date(ts);
  return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
}

onMounted(() => {
  void stats.ensureLoaded();
});

const period = ref<StatsPeriod>("30d");
const granularity = ref<SeriesGranularity>("day");

const periods: Array<{ id: StatsPeriod; label: string }> = [
  { id: "7d", label: "Неделя" },
  { id: "30d", label: "Месяц" },
  { id: "90d", label: "3 мес" },
  { id: "365d", label: "Год" },
  { id: "all", label: "Всё время" },
];

const periodLabel = computed(
  () => periods.find((p) => p.id === period.value)?.label ?? "Месяц",
);

const granularityOptions = computed<Array<{ id: SeriesGranularity; label: string }>>(() => {
  if (period.value === "90d") {
    return [
      { id: "day", label: "По дням" },
      { id: "week", label: "По неделям" },
    ];
  }
  if (period.value === "365d" || period.value === "all") {
    return [
      { id: "week", label: "По неделям" },
      { id: "month", label: "По месяцам" },
    ];
  }
  return [];
});

function selectPeriod(next: StatsPeriod) {
  period.value = next;
  if (next === "365d" || next === "all") {
    granularity.value = "month";
  } else {
    granularity.value = "day";
  }
  hideTip();
}

const trackSort = ref<RankSort>("time");
const artistSort = ref<RankSort>("time");
const albumSort = ref<RankSort>("time");
const includeFeatures = ref(true);

const trackLimit = ref(10);
const artistLimit = ref(10);
const historyLimit = ref(50);
const historyQuery = ref("");
const debouncedQuery = ref("");
let queryTimer: number | null = null;
watch(historyQuery, (val) => {
  if (queryTimer !== null) window.clearTimeout(queryTimer);
  queryTimer = window.setTimeout(() => {
    debouncedQuery.value = val;
    historyLimit.value = 50;
    queryTimer = null;
  }, 150);
});
onBeforeUnmount(() => {
  if (queryTimer !== null) window.clearTimeout(queryTimer);
});

const fileInput = ref<HTMLInputElement | null>(null);

const rankSorts: Array<{ id: RankSort; label: string }> = [
  { id: "time", label: "По времени" },
  { id: "plays", label: "По прослушиваниям" },
];

// Single shared range computed reused across all sections.
const range = computed(() => stats.periodRange(period.value));
const summaryPack = computed(() => stats.summary(period.value, range.value));
const summary = computed(() => summaryPack.value.current);
const streaks = computed(() => stats.streaks);

const headerSubtitle = computed(() => {
  const storage = stats.storageError
    ? "резервный режим"
    : "хранится на диске без лимита";
  if (active.value === "history") {
    return `полная история · ${storage}`;
  }
  const from = shortDayLabel(range.value.fromDay);
  const to = shortDayLabel(range.value.toDay);
  const activeDays = summary.value.activeDays;
  const activeText = activeDays
    ? plural(activeDays, "активный день", "активных дня", "активных дней")
    : "нет записей";
  return `${periodLabel.value.toLowerCase()} · ${from} – ${to} · ${activeText} · ${storage}`;
});

const historySummary = computed(() => {
  const count = stats.historyCount(debouncedQuery.value);
  if (debouncedQuery.value.trim()) {
    return plural(count, "найдена запись", "найдены записи", "найдено записей");
  }
  if (!count) return "История пуста";
  return `всего ${plural(count, "запись", "записи", "записей")}`;
});

const chartTitle = computed(() => {
  if (granularity.value === "month") return "Время по месяцам";
  if (granularity.value === "week") return "Время по неделям";
  return "Время по дням";
});

const series = computed(() =>
  stats.series(period.value, granularity.value, range.value),
);
const hasChartData = computed(() => series.value.some((r) => r.seconds > 0));
const chartPeak = computed(() => Math.max(1, ...series.value.map((r) => r.seconds)));

const axisTopLabel = computed(() => formatDurationCompact(chartPeak.value));
const axisMidLabel = computed(() => formatDurationCompact(chartPeak.value / 2));
const peakLabel = computed(() => formatDurationCompact(chartPeak.value));
const avgActiveLabel = computed(() =>
  formatDurationCompact(summary.value.avgPerActiveDaySec),
);

const points = computed<ChartPoint[]>(() => {
  const rows = series.value;
  const max = chartPeak.value;
  const usable = HEIGHT - PADDING * 2;
  const step = rows.length > 1 ? WIDTH / (rows.length - 1) : 0;

  return rows.map((row, i) => {
    const ratio = Math.min(1, row.seconds / max);
    const y = HEIGHT - PADDING - ratio * usable;
    return {
      ...row,
      x: rows.length > 1 ? i * step : WIDTH / 2,
      y,
      top: (y / HEIGHT) * 100,
    };
  });
});

const hoverBandWidth = computed(() => {
  const len = points.value.length;
  if (len <= 1) return 100;
  return Math.max(2, Math.min(12, 100 / len));
});

function curve(list: ChartPoint[]): string {
  if (!list.length) return "";
  const first = list[0]!;
  if (list.length === 1) return `M ${first.x} ${first.y}`;

  let path = `M ${first.x.toFixed(2)} ${first.y.toFixed(2)}`;
  for (let i = 0; i < list.length - 1; i += 1) {
    const p0 = list[Math.max(0, i - 1)]!;
    const p1 = list[i]!;
    const p2 = list[i + 1]!;
    const p3 = list[Math.min(list.length - 1, i + 2)]!;
    const c1x = p1.x + (p2.x - p0.x) / 6;
    const c2x = p2.x - (p3.x - p1.x) / 6;
    const lo = Math.min(p1.y, p2.y);
    const hi = Math.max(p1.y, p2.y);
    const clampY = (v: number) => Math.min(hi, Math.max(lo, v));
    const c1y = clampY(p1.y + (p2.y - p0.y) / 6);
    const c2y = clampY(p2.y - (p3.y - p1.y) / 6);
    path += ` C ${c1x.toFixed(2)} ${c1y.toFixed(2)}, ${c2x.toFixed(2)} ${c2y.toFixed(2)}, ${p2.x.toFixed(2)} ${p2.y.toFixed(2)}`;
  }
  return path;
}

const linePath = computed(() => curve(points.value));

const areaPath = computed(() => {
  const list = points.value;
  if (!list.length) return "";
  const first = list[0]!;
  const last = list[list.length - 1]!;
  return `${curve(list)} L ${last.x.toFixed(2)} ${HEIGHT} L ${first.x.toFixed(2)} ${HEIGHT} Z`;
});

const gridLines = [PADDING, HEIGHT / 2, HEIGHT - PADDING];

const axisTicks = computed(() => {
  const list = points.value;
  if (list.length <= 7) return list;
  const step = Math.ceil(list.length / 7);
  return list.filter((_, i) => i % step === 0 || i === list.length - 1);
});

const cards = computed(() => {
  const s = summary.value;
  const streakHint =
    streaks.value.best > 0
      ? `серия ${streaks.value.current} дн (рек. ${streaks.value.best})`
      : `в ${s.activeDays} активных днях`;

  return [
    {
      label: "Время прослушивания",
      value: formatHoursLabel(s.totalSeconds),
      suffix: " ч",
      delta: summaryPack.value.secondsDelta,
      hint: s.peakDay
        ? `пик: ${formatDurationCompact(s.peakDay.seconds)} (${shortDayLabel(s.peakDay.day)})`
        : periodLabel.value.toLowerCase(),
    },
    {
      label: "Прослушиваний",
      value: s.totalPlays.toLocaleString("ru-RU"),
      suffix: "",
      delta: summaryPack.value.playsDelta,
      hint: s.totalEvents
        ? `${s.finishedRate}% дослушано до конца`
        : "засчитанных воспроизведений",
    },
    {
      label: "Уникальных треков",
      value: s.uniqueTracks.toLocaleString("ru-RU"),
      suffix: "",
      delta: null,
      hint: plural(s.uniqueArtists, "исполнитель", "исполнителя", "исполнителей"),
    },
    {
      label: "Среднее / актив. день",
      value:
        s.avgPerActiveDaySec >= 3600
          ? formatHoursLabel(s.avgPerActiveDaySec)
          : Math.round(s.avgPerActiveDaySec / 60),
      suffix: s.avgPerActiveDaySec >= 3600 ? " ч" : " мин",
      delta: null,
      hint: streakHint,
    },
  ];
});

// Single-pass limit + 1 fetch for tracks, artists, and history
const topTracksRaw = computed(() =>
  stats.topTracks(period.value, trackSort.value, trackLimit.value + 1, range.value),
);
const topTracks = computed(() => topTracksRaw.value.slice(0, trackLimit.value));
const hasMoreTracks = computed(
  () => trackLimit.value < 50 && topTracksRaw.value.length > trackLimit.value,
);

const topArtistsRaw = computed(() =>
  stats.topArtists(
    period.value,
    artistSort.value,
    artistLimit.value + 1,
    includeFeatures.value,
    range.value,
  ),
);
const topArtists = computed(() => topArtistsRaw.value.slice(0, artistLimit.value));
const hasMoreArtists = computed(
  () => artistLimit.value < 50 && topArtistsRaw.value.length > artistLimit.value,
);

const topAlbums = computed(() =>
  stats.topAlbums(period.value, albumSort.value, 8, range.value),
);

const artistPeakValue = computed(() => {
  const rows = topArtists.value;
  if (!rows.length) return 1;
  return Math.max(
    1,
    ...rows.map((r) => (artistSort.value === "plays" ? r.plays : r.seconds)),
  );
});

function artistShare(row: RankRow): number {
  const val = artistSort.value === "plays" ? row.plays : row.seconds;
  return Math.max(4, Math.round((val / artistPeakValue.value) * 100));
}

function formatRankValue(row: RankRow, sort: RankSort): string {
  if (sort === "plays") return plural(row.plays, "раз", "раза", "раз");
  return formatDurationCompact(row.seconds);
}

const hourly = computed(() => stats.hourly(period.value, range.value));
const hourlyPeak = computed(() =>
  Math.max(1, ...hourly.value.map((h) => h.seconds)),
);
const peakHour = computed(() => {
  let best = hourly.value[0] ?? null;
  for (const h of hourly.value) {
    if (!best || h.seconds > best.seconds) best = h;
  }
  return best && best.seconds > 0 ? best : null;
});

const heatmap = computed(() => stats.heatmap(52));

function heatmapColor(level: 0 | 1 | 2 | 3 | 4): string {
  if (level === 0) return "var(--hover)";
  if (level === 1) return "color-mix(in srgb, var(--accent) 28%, transparent)";
  if (level === 2) return "color-mix(in srgb, var(--accent) 52%, transparent)";
  if (level === 3) return "color-mix(in srgb, var(--accent) 76%, transparent)";
  return "var(--accent)";
}

const recentPreview = computed(() => stats.historyLog(15, ""));

const historyRaw = computed(() =>
  stats.historyLog(historyLimit.value + 1, debouncedQuery.value),
);
const historyEntries = computed(() =>
  historyRaw.value.slice(0, historyLimit.value).map((item) => ({
    ...item,
    date: formatHistoryDate(item.at),
    time: formatHistoryTime(item.at),
  })),
);
const hasMoreHistory = computed(
  () => historyRaw.value.length > historyLimit.value,
);

// Single shared lightweight floating tooltip
const tip = ref({
  visible: false,
  x: 0,
  y: 0,
  title: "",
  line: "",
  sub: "",
});
let lastTipKey = "";

function showTip(
  target: HTMLElement,
  key: string,
  title: string,
  line: string,
  sub = "",
) {
  if (lastTipKey === key && tip.value.visible) return;
  lastTipKey = key;
  const rect = target.getBoundingClientRect();
  const clampedX = Math.max(90, Math.min(window.innerWidth - 90, rect.left + rect.width / 2));
  const y = Math.max(58, rect.top - 8);
  tip.value = { visible: true, x: clampedX, y, title, line, sub };
}

function hideTip() {
  if (!tip.value.visible) return;
  lastTipKey = "";
  tip.value.visible = false;
}

function onSeriesHover(ev: PointerEvent) {
  const el = (ev.target as HTMLElement | null)?.closest("[data-idx]") as HTMLElement | null;
  if (!el) return hideTip();
  const idx = Number(el.dataset.idx);
  const row = series.value[idx];
  if (!row) return hideTip();
  showTip(
    el,
    `s:${row.key}`,
    row.fullLabel,
    `${formatDurationCompact(row.seconds)} · ${plural(row.plays, "раз", "раза", "раз")}`,
    row.topArtist ? `топ: ${row.topArtist}` : "",
  );
}

function onHourHover(ev: PointerEvent) {
  const el = (ev.target as HTMLElement | null)?.closest("[data-idx]") as HTMLElement | null;
  if (!el) return hideTip();
  const idx = Number(el.dataset.idx);
  const h = hourly.value[idx];
  if (!h) return hideTip();
  showTip(
    el,
    `h:${h.hour}`,
    h.label,
    `${formatDurationCompact(h.seconds)} · ${plural(h.plays, "раз", "раза", "раз")}`,
  );
}

function onHeatmapHover(ev: PointerEvent) {
  const el = (ev.target as HTMLElement | null)?.closest("[data-w]") as HTMLElement | null;
  if (!el) return hideTip();
  const wi = Number(el.dataset.w);
  const di = Number(el.dataset.d);
  const cell = heatmap.value[wi]?.[di];
  if (!cell || cell.future) return hideTip();
  showTip(
    el,
    `m:${cell.day}`,
    cell.label,
    cell.seconds > 0
      ? `${formatDurationCompact(cell.seconds)} · ${plural(cell.plays, "раз", "раза", "раз")}`
      : "нет прослушиваний",
  );
}

async function playTrackById(id: string) {
  if (!id) return;
  try {
    const track = await api.track(id);
    await player.playQueue([track], 0);
  } catch {
    Notify.create({
      type: "warning",
      message: "Не удалось загрузить трек",
    });
  }
}

function openArtist(id: string) {
  if (!id) return;
  void router.push(`/artist/${id}`);
}

function openAlbum(id: string | null) {
  if (!id) return;
  void router.push(`/album/${id}`);
}

async function exportStats() {
  try {
    const content = await stats.exportJson();
    const stamp = new Date().toISOString().slice(0, 10);
    const filename = `mashiro-stats-${stamp}.json`;
    try {
      const savedPath = await api.exportTextFile(filename, content, null);
      Notify.create({
        type: "positive",
        message: `Статистика сохранена: ${savedPath}`,
      });
    } catch {
      const blob = new Blob([content], { type: "application/json" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = filename;
      a.click();
      URL.revokeObjectURL(url);
      Notify.create({
        type: "positive",
        message: `Экспортирован ${filename}`,
      });
    }
  } catch (err) {
    Notify.create({
      type: "negative",
      message: err instanceof Error ? err.message : "Ошибка экспорта",
    });
  }
}

function triggerImport() {
  fileInput.value?.click();
}

async function onImportFile(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = "";
  if (!file) return;
  try {
    const raw = await file.text();
    const count = await stats.importJson(raw, false);
    Notify.create({
      type: "positive",
      message: `Импортировано записей: ${count}`,
    });
  } catch (err) {
    Notify.create({
      type: "negative",
      message: err instanceof Error ? err.message : "Ошибка импорта",
    });
  }
}

async function clear() {
  const ok = await askConfirm({
    title: "Очистить статистику?",
    message:
      "Вся локальная история прослушиваний на диске будет удалена. Рекомендуется сначала сделать экспорт в JSON.",
    okLabel: "Очистить",
    danger: true,
  });
  if (ok) {
    await stats.clear();
    Notify.create({ type: "info", message: "Статистика очищена" });
  }
}
</script>
