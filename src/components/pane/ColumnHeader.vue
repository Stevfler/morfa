<script setup lang="ts">
import { computed } from 'vue'
import Icon from '../Icon.vue'
import type { Pane, SortKey } from '../../lib/store'
import { t } from '../../lib/i18n'

const props = defineProps<{ pane: Pane }>()
const p = props.pane
const searching = computed(() => !!p.search)
const cols = computed(() => [['name', searching.value ? t('pane.col.nameLocation') : t('pane.col.name')], ['size', t('pane.col.size')], ['modified', t('pane.col.modified')], ['ext', t('pane.col.kind')]] as [SortKey, string][])

function sortBy(key: SortKey) {
  p.sort = p.sort.key === key ? { key, asc: !p.sort.asc } : { key, asc: key === 'name' || key === 'ext' }
}
</script>

<template>
  <div class="file-cols mb-1 grid h-8 shrink-0 items-center gap-2 border-b border-line px-3 text-[12px] font-medium text-dim">
    <button v-for="[k, label] in cols"
      :key="k" class="flex min-w-0 items-center gap-1 hover:text-fg" :class="k !== 'name' && 'justify-end'" :disabled="searching" @click="sortBy(k)"
    >
      <span class="truncate">{{ label }}</span>
      <Icon name="arrow-down" v-if="p.sort.key === k && !p.filter && !searching" class="size-3 shrink-0 transition" :class="p.sort.asc && 'rotate-180'" />
    </button>
  </div>
</template>
