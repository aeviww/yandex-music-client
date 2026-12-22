import { ref, watch } from "vue";

export const animatedArtwork = ref(localStorage.getItem("animatedArtwork") !== "off");
watch(animatedArtwork, enabled => localStorage.setItem("animatedArtwork", enabled ? "on" : "off"));
