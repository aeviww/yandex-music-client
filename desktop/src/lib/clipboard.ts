import { Notify } from "quasar";

function legacyCopy(text: string): boolean {
  try {
    const field = document.createElement("textarea");
    field.value = text;
    field.setAttribute("readonly", "");
    field.style.position = "fixed";
    field.style.top = "-9999px";
    field.style.opacity = "0";
    document.body.appendChild(field);
    field.select();
    const copied = document.execCommand("copy");
    field.remove();
    return copied;
  } catch {
    return false;
  }
}

export async function copyText(
  text: string,
  done = "Скопировано",
  empty = "Нечего копировать",
): Promise<boolean> {
  if (!text) {
    Notify.create({ message: empty });
    return false;
  }

  try {
    await navigator.clipboard.writeText(text);
    Notify.create({ message: done });
    return true;
  } catch {
    if (legacyCopy(text)) {
      Notify.create({ message: done });
      return true;
    }
    Notify.create({ message: "Не удалось скопировать" });
    return false;
  }
}
