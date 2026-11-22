<template>
  <div class="web-list-item" @click="$emit('play', video)">
    <div class="web-cover">
      <img
        v-if="videoCoverSrc(video)"
        :src="videoCoverSrc(video)"
        referrerpolicy="no-referrer"
        loading="lazy"
        decoding="async"
        alt="cover"
      />
      <v-icon v-else size="24" opacity="0.45">
        {{ platform.icon }}
      </v-icon>
    </div>

    <div class="web-main">
      <div class="d-flex align-center flex-wrap" style="gap: 6px">
        <v-chip
          size="x-small"
          :color="platform.color"
          variant="flat"
          class="web-platform"
        >
          <v-icon start size="10">{{ platform.icon }}</v-icon>
          {{ t(platform.name) }}
        </v-chip>
        <span class="web-title" :title="video.title">{{ video.title }}</span>
      </div>
      <div class="web-author text-truncate">
        {{ video.author || t("未知作者") }}
      </div>
      <div class="web-desc" :title="video.description || ''">
        {{ video.description || t("（无描述）") }}
      </div>
      <div v-if="video.tags.length" class="d-flex flex-wrap mt-1" style="gap: 4px">
        <v-chip
          v-for="tag in video.tags"
          :key="tag.id"
          size="x-small"
          :color="tag.color"
          variant="flat"
        >
          {{ tag.name }}
        </v-chip>
      </div>
    </div>

    <div class="web-actions" @click.stop>
      <v-btn
        icon
        size="small"
        variant="text"
        :title="t('查看')"
        @click="$emit('play', video)"
      >
        <v-icon>mdi-open-in-new</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        variant="text"
        :title="t('编辑')"
        @click="$emit('edit', video)"
      >
        <v-icon>mdi-pencil</v-icon>
      </v-btn>
      <v-btn
        icon
        size="small"
        variant="text"
        color="error"
        :title="t('删除')"
        @click="$emit('delete', video.id)"
      >
        <v-icon>mdi-delete</v-icon>
      </v-btn>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { VideoRow } from "../types";
import { getPlatform } from "../platforms";
import { videoCoverSrc } from "../utils/media";
import { t } from "../i18n";

const props = defineProps<{ video: VideoRow }>();
defineEmits<{
  play: [video: VideoRow];
  edit: [video: VideoRow];
  delete: [id: number];
}>();

const platform = computed(() => getPlatform(props.video.platform));
</script>

<style scoped>
.web-list-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border: 1px solid rgba(var(--v-theme-on-surface), 0.1);
  border-radius: 10px;
  background: rgba(var(--v-theme-surface), 0.75);
  cursor: pointer;
  transition:
    border-color 0.15s ease,
    background 0.15s ease;
}
.web-list-item:hover {
  border-color: rgba(var(--v-theme-primary), 0.35);
  background: rgba(var(--v-theme-primary), 0.04);
}
.web-cover {
  width: 84px;
  height: 60px;
  flex: 0 0 84px;
  border-radius: 7px;
  overflow: hidden;
  display: grid;
  place-items: center;
  background: rgba(var(--v-theme-on-surface), 0.06);
}
.web-cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.web-main {
  flex: 1 1 auto;
  min-width: 0;
}
.web-title {
  font-size: 14px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.web-author {
  margin-top: 3px;
  font-size: 12px;
  opacity: 0.65;
}
.web-desc {
  margin-top: 2px;
  font-size: 12px;
  opacity: 0.58;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.web-actions {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
}
.web-platform {
  flex: 0 0 auto;
}
</style>
