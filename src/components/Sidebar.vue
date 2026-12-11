<script setup lang="ts">
import { computed } from 'vue'
import type { IconName } from '../lib/icons'
import Icon from './Icon.vue'
import DrivesSection from './sidebar/DrivesSection.vue'
import TagsSection from './tags/TagsSection.vue'
import CloudSection from './cloud/CloudSection.vue'
import { state, pane, go, frecencyScore } from '../lib/store'
import { basename, keyLabel } from '../lib/util'
import { dropTarget } from '../composables/useDragDrop'
import { t } from '../lib/i18n'

const ICONS: Record<string, IconName> = {
  home: 'home', desktop: 'monitor', downloads: 'download', documents: 'file-text',
  pictures: 'image', music: 'music', videos: 'video',
}

const folders = computed(() => state.places.filter((p) => !['disk', 'removable'].includes(p.kind)))
const recent = computed(() =>
  Object.keys(state.frecency)
    .filter((p) => !state.bookmarks.includes(p) && !state.places.some((pl) => pl.path === p))
    .sort((a, b) => frecencyScore(b) - frecencyScore(a))
    .slice(0, 6),
)
const current = computed(() => pane().path)

</script>

<template>
  <aside class="flex w-48 shrink-0 flex-col gap-5 overflow-y-auto px-2 py-2 lg:w-56">
    <section>
      <h3 class="heading">{{ t('sidebar.places') }}</h3>
      <button
        v-for="p in folders" :key="p.path"
        class="item" :class="[current === p.path && 'on', dropTarget === p.path && 'bg-accent-soft ring-1 ring-accent']" :data-drop="p.path"
        @click="go(pane(), p.path)"
      >
        <Icon :name="ICONS[p.kind]" class="size-4 shrink-0" /><span class="truncate">{{ p.name }}</span>
      </button>
    </section>

    <section data-drop-fav>
      <h3 class="heading">{{ t('sidebar.favorites') }}</h3>
      <p v-if="!state.bookmarks.length" class="mx-2 rounded-lg bg-raised/50 px-3 py-2.5 text-[11.5px] leading-snug text-faint">
        {{ t('sidebar.favEmpty') }} <kbd>{{ keyLabel('Ctrl+D') }}</kbd>
      </p>
      <button
        v-for="b in state.bookmarks" :key="b"
        class="item group" :class="[current === b && 'on', dropTarget === b && 'bg-accent-soft ring-1 ring-accent']" :title="b" :data-drop="b"
        @click="go(pane(), b)"
      >
        <Icon name="star" class="size-4 shrink-0 text-warn" /><span class="truncate">{{ basename(b) || b }}</span>
        <Icon name="x" class="ml-auto size-3.5 shrink-0 opacity-0 group-hover:opacity-60 hover:!opacity-100"
           @click.stop="state.bookmarks.splice(state.bookmarks.indexOf(b), 1)" />
      </button>
    </section>

    <section v-if="recent.length">
      <h3 class="heading">{{ t('sidebar.frequent') }}</h3>
      <button v-for="r in recent" :key="r" class="item" :class="current === r && 'on'" :title="r" @click="go(pane(), r)">
        <Icon name="clock" class="size-4 shrink-0" /><span class="truncate">{{ basename(r) || r }}</span>
      </button>
    </section>

    <CloudSection />

    <TagsSection />

    <DrivesSection />
  </aside>
</template>

<style scoped>
@reference '../style.css';
.heading {
  @apply px-2 pb-1.5 text-[11px] font-semibold uppercase tracking-wide text-dim;
}
.item {
  @apply flex h-9 w-full items-center gap-2.5 rounded-lg px-2.5 text-left text-[13px] text-dim transition hover:bg-raised hover:text-fg;
}
.item.on {
  @apply bg-accent-soft text-fg;
}
</style>
