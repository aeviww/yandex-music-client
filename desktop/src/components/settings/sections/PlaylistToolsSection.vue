<template>
  <SettingsSection id="settings-playlists" title="Плейлисты" icon="ph:playlist">
    <div class="transfer">
      <section>
        <h3>Экспорт</h3>
        <p>Сохрани список треков в текстовом файле или таблице.</p>
        <div class="controls">
          <InterfaceSelect
            v-model="exportKind"
            label="Что экспортировать"
            :disable="busy"
            :options="[
              { value: 'all', label: 'Все плейлисты' },
              { value: 'liked', label: 'Мне нравится' },
              ...playlists,
            ]"
          />
          <div class="formats" role="group" aria-label="Формат файла">
            <button
              type="button"
              v-for="ext in formats"
              :key="ext"
              :aria-pressed="format === ext"
              :disabled="busy"
              @click="format = ext"
            >
              {{ ext.toUpperCase() }}
            </button>
          </div>
          <button
            type="button"
            class="action-button enable-service"
            :disabled="busy"
            @click="runExport"
          >
            <Icon name="ph:download-simple" :size="18" />
            {{ operation === "export" ? "Сохраняю…" : "Экспортировать" }}
          </button>
        </div>
        <p v-if="exportPath" class="result" role="status">
          Сохранено в {{ exportPath }}
        </p>
      </section>

      <section>
        <h3>Импорт</h3>
        <p>Вставь список или выбери файл. Каждый трек с новой строки.</p>
        <div class="editor">
          <textarea
            v-model="importText"
            :disabled="busy"
            aria-label="Список треков"
            rows="4"
            placeholder="Исполнитель - Название трека"
            @input="
              fileName = '';
              missed = [];
              summary = '';
            "
          />
          <div class="toolbar">
            <button
              type="button"
              class="file"
              :disabled="busy"
              @click="pickFile"
            >
              <Icon name="ph:paperclip" :size="17" />{{
                fileName ? "Заменить файл" : "Выбрать файл"
              }}
            </button>
            <span class="filename" :title="fileName">{{
              fileName || "TXT, CSV"
            }}</span>
            <span v-if="importText.trim()" class="count"
              >{{ lines.length }} / 400</span
            >
            <input
              ref="fileInput"
              type="file"
              accept=".txt,.csv,text/plain,text/csv"
              hidden
              @change="onFilePicked"
            />
          </div>
        </div>
        <div class="controls">
          <InterfaceSelect
            v-model="targetKind"
            label="Куда добавить треки"
            :disable="busy"
            :options="[
              { value: '', label: 'Выбери плейлист' },
              { value: '__new__', label: 'Создать плейлист' },
              ...playlists,
            ]"
          />
          <button
            type="button"
            class="action-button enable-service"
            :disabled="
              busy || !targetKind || !lines.length || lines.length > 400
            "
            @click="runImport"
          >
            <Icon name="ph:upload-simple" :size="18" />
            {{
              operation === "import" ? "Импорт " + progress : "Импортировать"
            }}
          </button>
        </div>
        <p v-if="lines.length > 400" class="result" role="alert">
          За один раз можно добавить до 400 треков. Раздели список на части.
        </p>
        <p v-if="summary" class="result" role="status">{{ summary }}</p>
        <p v-if="missed.length" class="result" role="status">
          Пропущены {{ missed.slice(0, 8).join(", ") }}
        </p>
      </section>
    </div>
  </SettingsSection>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import { Notify } from "quasar";
import { api } from "@/api/client";
import type { Track } from "@/api/types";
import InterfaceSelect from "@/components/layout/InterfaceSelect.vue";
import SettingsSection from "@/components/settings/SettingsSection.vue";
import { askText } from "@/lib/dialogs";
import { artistNames, formatDuration } from "@/lib/format";
import { useLibraryStore } from "@/stores/library";
import { useUiStore } from "@/stores/ui/index";

const library = useLibraryStore();
const ui = useUiStore();

const exportKind = ref("all");
const format = ref<"txt" | "csv">("txt");
const exportPath = ref("");
const importText = ref("");
const fileInput = ref<HTMLInputElement | null>(null);
const fileName = ref("");
const targetKind = ref("");
const missed = ref<string[]>([]);
const summary = ref("");
const operation = ref<"export" | "import" | "read" | null>(null);
const busy = computed(() => operation.value !== null);
const formats = ["txt", "csv"] as const;
const playlists = computed(() =>
  library.playlists.map((pl) => ({ label: pl.title, value: String(pl.kind) })),
);
const lines = computed(parseLines);
const progress = ref("");

function escapeCsv(value: string): string {
  return `"${value.replace(/"/g, '""')}"`;
}

function render(title: string, tracks: Track[]): string {
  if (format.value === "csv") {
    const head = "playlist,title,artists,album,duration,track_id";
    const rows = tracks.map((t) =>
      [
        title,
        t.title,
        artistNames(t.artists),
        t.album_title ?? "",
        formatDuration(t.duration_ms || 0),
        t.id,
      ]
        .map(escapeCsv)
        .join(","),
    );
    return [head, ...rows].join("\n");
  }
  const lines = tracks.map((t) => `${artistNames(t.artists)} - ${t.title}`);
  return [`# ${title} (${tracks.length})`, ...lines, ""].join("\n");
}

async function runExport() {
  operation.value = "export";
  exportPath.value = "";
  try {
    if (!library.playlists.length) await library.init();

    const jobs: Array<{ title: string; tracks: Track[] }> = [];

    if (exportKind.value === "liked" || exportKind.value === "all") {
      const liked = await api.likedTracks().catch(() => [] as Track[]);
      jobs.push({ title: "Мне нравится", tracks: liked });
    }

    if (exportKind.value === "all") {
      for (const pl of library.playlists) {
        const tracks = await api
          .playlistTracks(pl.kind)
          .catch(() => [] as Track[]);
        jobs.push({ title: pl.title, tracks });
      }
    } else if (exportKind.value !== "liked") {
      const kind = Number(exportKind.value);
      const pl = library.playlists.find((p) => p.kind === kind);
      const tracks = await api.playlistTracks(kind).catch(() => [] as Track[]);
      jobs.push({ title: pl?.title ?? `Плейлист ${kind}`, tracks });
    }

    if (exportKind.value === "all") {
      const seen = new Set<string>();
      for (const job of jobs) {
        job.tracks = job.tracks.filter((track) => {
          if (seen.has(track.id)) return false;
          seen.add(track.id);
          return true;
        });
      }
    }

    const body = jobs.map((job) => render(job.title, job.tracks)).join("\n");
    const stamp = new Date().toISOString().slice(0, 10);
    const name = `mashiro-${
      exportKind.value === "all" ? "library" : "playlist"
    }-${stamp}.${format.value}`;

    const path = await api.exportTextFile(
      name,
      body,
      ui.settings.downloadDir || null,
    );
    exportPath.value = path;
  } catch (e) {
    Notify.create({
      type: "negative",
      message: e instanceof Error ? e.message : "Не удалось экспортировать",
    });
  } finally {
    operation.value = null;
  }
}

function pickFile() {
  fileInput.value?.click();
}

async function onFilePicked(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  operation.value = "read";
  try {
    importText.value = await file.text();
    fileName.value = file.name;
    missed.value = [];
    summary.value = "";
  } catch (e) {
    Notify.create({
      type: "negative",
      message: e instanceof Error ? e.message : "Файл не прочитался",
    });
  } finally {
    operation.value = null;
    input.value = "";
  }
}

function parseLines(): string[] {
  const text = importText.value.trim();
  // Read the quoted columns of the CSV produced by render(), including escaped quotes.
  if (text.startsWith("playlist,title,artists,album,duration,track_id")) {
    const rows = text.matchAll(
      /^"(?:""|[^"])*","((?:""|[^"])*)","((?:""|[^"])*)",/gm,
    );
    return Array.from(rows, ([, title, artists]) =>
      (artists + " - " + title).replace(/""/g, '"'),
    );
  }
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"))
    .map((line) => line.replace(/^"|"$/g, ""));
}

async function runImport() {
  const batch = lines.value;
  if (!batch.length || batch.length > 400 || busy.value) return;
  let kind = Number(targetKind.value);

  if (targetKind.value === "__new__") {
    const title = await askText({
      title: "Новый плейлист",
      placeholder: "Название плейлиста",
      okLabel: "Создать",
    });
    if (!title) return;
    const created = await library.createPlaylist(title);
    if (!created) {
      Notify.create({
        type: "negative",
        message: "Не удалось создать плейлист",
      });
      return;
    }
    kind = created.kind;
    targetKind.value = String(created.kind);
  }

  if (!kind) return;

  operation.value = "import";
  missed.value = [];
  summary.value = "";
  let added = 0;

  try {
    for (let i = 0; i < batch.length; i++) {
      progress.value = `${i + 1}/${batch.length}`;
      const line = batch[i] ?? "";
      const clean = line
        .replace(/\s+[-–—]\s+/g, " ")
        .replace(/\s+/g, " ")
        .trim();
      const found = await api.search(clean).catch(() => null);
      const track = found?.tracks?.[0];
      if (!track) {
        missed.value.push(line);
        continue;
      }
      await api
        .playlistAdd(kind, track.id, track.album_id || track.id, 0)
        .then(() => {
          added += 1;
        })
        .catch(() => {
          missed.value.push(line);
        });
    }
    await library.refreshPlaylists();
    summary.value = `Добавлено ${added} из ${batch.length}`;
  } finally {
    operation.value = null;
    progress.value = "";
  }
}
</script>

<style scoped>
.transfer {
  container-type: inline-size;
}
section {
  padding: 8px 0 28px;
}
section + section {
  border-top: 1px solid var(--line);
  padding-top: 26px;
}
h3 {
  margin: 0;
  font-size: calc(17px * var(--text-scale, 1));
  font-weight: 650;
  line-height: 1.35;
}
p {
  margin: 5px 0 16px;
  font-size: calc(13px * var(--text-scale, 1));
  line-height: 1.55;
  color: var(--fg-dim);
}
.controls,
.formats,
.toolbar,
.file {
  display: flex;
  align-items: center;
  gap: 10px;
}
.controls {
  flex-wrap: wrap;
}
.controls .interface-select {
  flex: 1 1 190px;
  min-width: 0;
}
.action-button {
  min-height: 42px;
  min-width: 168px;
}
button:disabled {
  opacity: 0.48;
  cursor: default;
}
.action-button:disabled {
  background: var(--surface-2);
  color: var(--fg-dim);
  opacity: 1;
}
.formats {
  background: var(--surface-2);
  padding: 4px;
  gap: 2px;
  border-radius: 10px;
}
.formats button,
.file {
  background: transparent;
  color: var(--fg-dim);
  font-weight: 600;
  font-size: 13px;
  border-radius: 7px;
  transition:
    background 0.16s,
    color 0.16s;
}
.formats button {
  height: 34px;
  padding: 0 15px;
}
.formats button:hover,
.file:hover {
  color: var(--fg);
  background: var(--hover);
}
.formats [aria-pressed="true"],
.formats [aria-pressed="true"]:hover {
  background: var(--fg);
  color: var(--bg);
}
.editor {
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: 12px;
  overflow: hidden;
  margin-bottom: 12px;
  transition: border-color 0.18s;
}
.editor:focus-within {
  border-color: var(--accent);
}
textarea {
  display: block;
  width: 100%;
  min-height: 110px;
  padding: 15px 16px;
  resize: vertical;
  outline: none;
  border: none;
  background: transparent;
  color: var(--fg);
  font: inherit;
  line-height: 1.65;
}
textarea::placeholder,
.filename,
.count {
  color: var(--fg-dim);
}
.toolbar {
  border-top: 1px solid var(--line);
  padding: 7px 15px 7px 7px;
  font-size: 12px;
}
.file {
  gap: 6px;
  color: var(--fg);
  padding: 8px;
  flex: none;
}
.filename {
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.count {
  margin-left: auto;
  flex: none;
  font-variant-numeric: tabular-nums;
}
.result {
  margin: 12px 0 0;
  overflow-wrap: anywhere;
}
@media (max-height: 680px) {
  section {
    padding: 0 0 16px;
  }
  section + section {
    padding-top: 16px;
  }
  p {
    margin: 3px 0 10px;
  }
  textarea {
    min-height: 84px;
    height: 84px;
    padding: 10px 14px;
  }
  .toolbar {
    padding-block: 3px;
  }
  .editor {
    margin-bottom: 10px;
  }
}
@container (max-width: 550px) {
  .controls .interface-select {
    flex-basis: 100%;
  }
  .action-button {
    flex: 1;
    min-width: 0;
  }
}
</style>
