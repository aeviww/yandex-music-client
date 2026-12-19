import { computed } from "vue";
import type { AiTrackAction } from "./defaults";
import { useUiStore } from "./index";

export const aiActions: Array<{ value: AiTrackAction; label: string }> = [
  { value: "none", label: "Ничего не делать" },
  { value: "skip", label: "Пропускать" },
  { value: "dislike", label: "Ставить дизлайк и пропускать" },
];

type QueueEnd = "stop" | "repeat" | "wave";

export const queueEndOptions: Array<{ value: QueueEnd; label: string }> = [
  { value: "stop", label: "Остановиться" },
  { value: "repeat", label: "Повтор плейлиста" },
  { value: "wave", label: "Моя волна по плейлисту" },
];

export function useQueueEnd() {
  const ui = useUiStore();
  const queueEnd = computed<QueueEnd>(() => {
    if (ui.settings.repeatPlaylistAlways) return "repeat";
    return ui.settings.autoWaveOnQueueEnd ? "wave" : "stop";
  });

  function setQueueEnd(mode: QueueEnd) {
    ui.set("repeatPlaylistAlways", mode === "repeat");
    ui.set("autoWaveOnQueueEnd", mode === "wave");
    if (mode === "wave") ui.set("autoWaveSource", "playlist");
  }
  return { queueEnd, setQueueEnd };
}
