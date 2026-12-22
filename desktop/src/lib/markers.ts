import { computed, ref } from "vue";
import { assets } from "./appearanceFiles";

export const markers = [
  { id: "cat", name: "Радужный кот" },
  { id: "berry", name: "Клубника" },
  { id: "star", name: "Звезда" },
  { id: "ghost", name: "Привидение" },
];

const key = "mashiro.playerMarker";
export const selectedMarker = ref(localStorage.getItem(key) ?? "file");
export const markerUrl = computed(() => {
  const id = selectedMarker.value;
  if (id === "file") return assets.marker;
  if (markers.some(item => item.id === id)) return "/markers/" + id + ".svg";
  return undefined;
});

export function selectMarker(id: string) {
  selectedMarker.value = id;
  localStorage.setItem(key, id);
}
