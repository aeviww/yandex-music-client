import { boot } from "quasar/wrappers";
import { h, defineComponent, type PropType } from "vue";
import { iconLoaded, Icon as IconifyIcon } from "@iconify/vue";
import "virtual:nuxt-icon-bundle/register";
import { legacyNavIcons, previousIcons } from "./legacyNavIcons";

const GlobalIcon = defineComponent({
  name: "AppIcon",
  props: {
    name: { type: String as PropType<string>, required: true },
    size: { type: [Number, String] as PropType<number | string>, default: 20 },
  },
  setup(props) {
    return () => {
      const name = props.name.startsWith("mingcute:")
        ? legacyNavIcons[props.name.slice(9)]
        : props.name.startsWith("lucide:")
          ? previousIcons[props.name.slice(7)]
          : props.name;
      return h(IconifyIcon, {
        icon: name && iconLoaded(name) ? name : "ph:music-notes",
        width: props.size,
        height: props.size,
        class: "ic",
      });
    };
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
