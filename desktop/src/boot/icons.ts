import { boot } from "quasar/wrappers";
import { h, defineComponent, type PropType } from "vue";
import { addCollection, iconLoaded, Icon as IconifyIcon } from "@iconify/vue";
import { iconCollections } from "./iconify-data";

for (const collection of iconCollections) {
  addCollection(collection as unknown as Parameters<typeof addCollection>[0]);
}

const GlobalIcon = defineComponent({
  name: "AppIcon",
  props: {
    name: { type: String as PropType<string>, required: true },
    size: { type: [Number, String] as PropType<number | string>, default: 20 },
  },
  setup(props) {
    return () =>
      h(IconifyIcon, {
        icon: iconLoaded(props.name) ? props.name : "mingcute:music-2-line",
        width: props.size,
        height: props.size,
        class: "ic",
      });
  },
});

declare module "vue" {
  interface GlobalComponents {
    Icon: typeof GlobalIcon;
  }
}

export default boot(({ app }) => {
  app.component("Icon", GlobalIcon);
});
