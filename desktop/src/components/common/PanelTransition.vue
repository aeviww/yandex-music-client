<template>
  <Transition
    enter-active-class="transition-[opacity,transform] duration-[220ms] ease-out"
    leave-active-class="pointer-events-none transition-[opacity,transform] duration-[160ms] ease-in"
    enter-from-class="translate-y-1 scale-[0.99] opacity-0"
    leave-to-class="translate-y-1 scale-[0.99] opacity-0"
  >
    <slot />
  </Transition>
</template>
