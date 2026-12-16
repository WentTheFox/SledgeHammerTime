<script setup lang="ts">
import { dateTimeLibraryInject, timestampInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtButtonGroup from '@/Reusable/HtButtonGroup.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import HtLoadingIndicator from '@/Reusable/HtLoadingIndicator.vue';
import {
  decodeTimezoneMap,
  formatOffsetMinutes,
  getCanonicalZoneName,
  getZoneOffsetMinutes,
  TimezoneMapData,
  TimezoneMapZone,
} from '@/utils/timezone-map';
import timezoneMapUrl from '../../../../data/timezone-map.json?url';
import { faArrowsToCircle, faMagnifyingGlassMinus, faMagnifyingGlassPlus } from '@fortawesome/free-solid-svg-icons';
import { computed, inject, onMounted, reactive, ref, shallowRef } from 'vue';

const model = defineModel<string>();
const emit = defineEmits<{
  (e: 'select', zoneName: string): void;
}>();

interface MapZone extends TimezoneMapZone {
  /**
   * The name of the zone as the browser lists it, which is what the timezone dropdown uses
   */
  zoneName: string | null;
  canonical: string | null;
}

interface LoadedMap {
  width: number;
  height: number;
  zones: MapZone[];
}

// Shared between every instance and only loaded the first time a map is shown
let mapDataPromise: Promise<TimezoneMapData> | null = null;
const loadMapData = () => {
  mapDataPromise ??= fetch(timezoneMapUrl).then(response => {
    if (!response.ok) throw new Error(`Failed to load the timezone map (${response.status})`);
    return response.json() as Promise<TimezoneMapData>;
  });
  mapDataPromise.catch(() => {
    mapDataPromise = null;
  });
  return mapDataPromise;
};

const dtl = inject(dateTimeLibraryInject);
const timestampState = inject(timestampInject, null);

const map = shallowRef<LoadedMap | null>(null);
const loadFailed = ref(false);
const hoveredZone = shallowRef<MapZone | null>(null);

const load = async () => {
  loadFailed.value = false;
  try {
    const data = await loadMapData();
    const namesByCanonical = new Map<string, string>();
    for (const name of dtl?.value.timezoneNames ?? []) {
      const canonical = getCanonicalZoneName(name);
      if (canonical && !namesByCanonical.has(canonical)) namesByCanonical.set(canonical, name);
    }
    const zones = decodeTimezoneMap(data).map((zone): MapZone => {
      const canonical = getCanonicalZoneName(zone.tzid);
      return { ...zone, canonical, zoneName: canonical ? (namesByCanonical.get(canonical) ?? null) : null };
    });
    map.value = { width: data.width, height: data.height, zones };
    resetView();
  } catch (e) {
    console.error(e);
    loadFailed.value = true;
  }
};
onMounted(load);

// Offsets follow the selected timestamp, so zones that observe DST are grouped correctly for the chosen date
const referenceDate = computed(() => timestampState?.currentTimestamp.value?.toDate() ?? new Date());
const offsetsByTzid = computed(() => {
  const date = referenceDate.value;
  const offsets = new Map<string, number | null>();
  for (const zone of map.value?.zones ?? []) {
    offsets.set(zone.tzid, getZoneOffsetMinutes(zone.tzid, date));
  }
  return offsets;
});

const selectedCanonical = computed(() => (model.value ? getCanonicalZoneName(model.value) : null));
const selectedZone = computed(() => map.value?.zones.find(zone => zone.canonical !== null && zone.canonical === selectedCanonical.value) ?? null);
const infoZone = computed(() => hoveredZone.value ?? selectedZone.value);
const infoOffset = computed(() => {
  const offset = infoZone.value ? offsetsByTzid.value.get(infoZone.value.tzid) : null;
  return offset == null ? null : formatOffsetMinutes(offset);
});
const hoveredOffset = computed(() => (hoveredZone.value ? offsetsByTzid.value.get(hoveredZone.value.tzid) ?? null : null));

const zoneClasses = (zone: MapZone) => ({
  'timezone-map-zone': true,
  selected: zone === selectedZone.value,
  hovered: zone === hoveredZone.value,
  'same-offset': hoveredOffset.value !== null && offsetsByTzid.value.get(zone.tzid) === hoveredOffset.value,
  unavailable: zone.zoneName === null,
});

const selectZone = (zone: MapZone) => {
  if (!zone.zoneName) return;
  model.value = zone.zoneName;
  emit('select', zone.zoneName);
};

// Zooming and panning works by changing the viewBox
const MAX_ZOOM = 16;
const view = reactive({ x: 0, y: 0, width: 1, height: 1 });
const viewBox = computed(() => `${view.x} ${view.y} ${view.width} ${view.height}`);
const zoom = computed(() => (map.value ? map.value.width / view.width : 1));

const clampView = () => {
  if (!map.value) return;
  view.x = Math.min(Math.max(view.x, 0), map.value.width - view.width);
  view.y = Math.min(Math.max(view.y, 0), map.value.height - view.height);
};
const resetView = () => {
  if (!map.value) return;
  view.x = 0;
  view.y = 0;
  view.width = map.value.width;
  view.height = map.value.height;
};
/**
 * Zooms by the given factor, keeping the point at (cx, cy) in map coordinates in place
 */
const zoomBy = (factor: number, cx = view.x + view.width / 2, cy = view.y + view.height / 2) => {
  if (!map.value) return;
  const newWidth = Math.min(Math.max(view.width / factor, map.value.width / MAX_ZOOM), map.value.width);
  const scale = newWidth / view.width;
  view.x = cx - (cx - view.x) * scale;
  view.y = cy - (cy - view.y) * scale;
  view.width = newWidth;
  view.height = map.value.height * (newWidth / map.value.width);
  clampView();
};

const svgEl = ref<SVGSVGElement>();
const toMapPoint = (clientX: number, clientY: number): [number, number] => {
  const rect = svgEl.value?.getBoundingClientRect();
  if (!rect || rect.width === 0) return [view.x, view.y];
  return [view.x + (clientX - rect.left) / rect.width * view.width, view.y + (clientY - rect.top) / rect.height * view.height];
};

const handleWheel = (e: WheelEvent) => {
  e.preventDefault();
  zoomBy(e.deltaY < 0 ? 1.25 : 0.8, ...toMapPoint(e.clientX, e.clientY));
};

// Pointer tracking for dragging, pinch zooming, and telling clicks apart from drags
const DRAG_THRESHOLD_PX = 5;
const pointers = new Map<number, { x: number; y: number }>();
let dragDistance = 0;
let pinchDistance: number | null = null;

const getPinchDistance = () => {
  const [a, b] = [...pointers.values()];
  return Math.hypot(a.x - b.x, a.y - b.y);
};
const handlePointerDown = (e: PointerEvent) => {
  pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
  if (pointers.size === 1) dragDistance = 0;
  if (pointers.size === 2) pinchDistance = getPinchDistance();
};
const handlePointerMove = (e: PointerEvent) => {
  const previous = pointers.get(e.pointerId);
  if (!previous || !svgEl.value) return;
  const current = { x: e.clientX, y: e.clientY };
  pointers.set(e.pointerId, current);
  if (pointers.size === 2 && pinchDistance) {
    const distance = getPinchDistance();
    const [a, b] = [...pointers.values()];
    zoomBy(distance / pinchDistance, ...toMapPoint((a.x + b.x) / 2, (a.y + b.y) / 2));
    pinchDistance = distance;
    dragDistance = Infinity;
    return;
  }
  const dx = current.x - previous.x;
  const dy = current.y - previous.y;
  dragDistance += Math.hypot(dx, dy);
  if (dragDistance < DRAG_THRESHOLD_PX) return;
  // Only capture once it's clearly a drag, so a plain click still reaches the zone under the pointer
  if (!svgEl.value.hasPointerCapture(e.pointerId)) svgEl.value.setPointerCapture(e.pointerId);
  const rect = svgEl.value.getBoundingClientRect();
  view.x -= dx / rect.width * view.width;
  view.y -= dy / rect.height * view.height;
  clampView();
};
const handlePointerUp = (e: PointerEvent) => {
  pointers.delete(e.pointerId);
  if (pointers.size < 2) pinchDistance = null;
};
const handleZoneClick = (zone: MapZone) => {
  if (dragDistance >= DRAG_THRESHOLD_PX) return;
  selectZone(zone);
};
const handleZoneEnter = (zone: MapZone, e: PointerEvent) => {
  if (e.pointerType === 'mouse') hoveredZone.value = zone;
};
</script>

<template>
  <div class="timezone-map">
    <div
      v-if="!map"
      class="timezone-map-placeholder"
    >
      <template v-if="loadFailed">
        <span>{{ $t('timestampPicker.picker.map.loadError') }}</span>
        <HtButton @click="load">
          {{ $t('timestampPicker.picker.map.retry') }}
        </HtButton>
      </template>
      <HtLoadingIndicator
        v-else
        size="2em"
      />
    </div>
    <template v-else>
      <div class="timezone-map-frame">
        <svg
          ref="svgEl"
          :viewBox="viewBox"
          :class="['timezone-map-svg', { zoomed: zoom > 1 }]"
          :style="{ aspectRatio: `${map.width} / ${map.height}` }"
          role="img"
          :aria-label="$t('timestampPicker.picker.map.label')"
          @wheel="handleWheel"
          @pointerdown="handlePointerDown"
          @pointermove="handlePointerMove"
          @pointerup="handlePointerUp"
          @pointercancel="handlePointerUp"
          @pointerleave="hoveredZone = null"
        >
          <path
            v-for="zone in map.zones"
            :key="zone.tzid"
            :d="zone.path"
            :class="zoneClasses(zone)"
            :style="{ strokeWidth: `${0.5 / zoom}px` }"
            @pointerenter="handleZoneEnter(zone, $event)"
            @click="handleZoneClick(zone)"
          />
          <!-- Drawn again on top, so its outline isn't hidden by its neighbors -->
          <path
            v-if="selectedZone"
            :d="selectedZone.path"
            class="timezone-map-zone-outline"
            :style="{ strokeWidth: `${1.5 / zoom}px` }"
          />
        </svg>
        <HtButtonGroup class="timezone-map-controls">
          <HtButton
            :icon-only="true"
            :icon-start="faMagnifyingGlassPlus"
            :title="$t('timestampPicker.picker.map.zoomIn')"
            :disabled="zoom >= MAX_ZOOM"
            @click="zoomBy(2)"
          />
          <HtButton
            :icon-only="true"
            :icon-start="faMagnifyingGlassMinus"
            :title="$t('timestampPicker.picker.map.zoomOut')"
            :disabled="zoom <= 1"
            @click="zoomBy(0.5)"
          />
          <HtButton
            :icon-only="true"
            :icon-start="faArrowsToCircle"
            :title="$t('timestampPicker.picker.map.resetZoom')"
            :disabled="zoom <= 1"
            @click="resetView"
          />
        </HtButtonGroup>
      </div>
      <div
        class="timezone-map-info"
        aria-live="polite"
      >
        <template v-if="infoZone">
          <strong>{{ infoZone.zoneName ?? infoZone.tzid }}</strong>
          <span v-if="infoOffset">{{ infoOffset }}</span>
          <span
            v-if="!infoZone.zoneName"
            class="timezone-map-unavailable"
          >{{ $t('timestampPicker.picker.map.unavailable') }}</span>
        </template>
        <span
          v-else
          class="timezone-map-hint"
        >{{ $t('timestampPicker.picker.map.hint') }}</span>
      </div>
      <!-- The boundaries are derived from OpenStreetMap data and published under the ODbL, which requires attribution -->
      <div class="timezone-map-attribution">
        {{ $t('timestampPicker.picker.map.attribution') }}
        <HtExternalLink href="https://github.com/evansiroky/timezone-boundary-builder">
          timezone-boundary-builder
        </HtExternalLink>
        ·
        <HtExternalLink href="https://www.openstreetmap.org/copyright">
          © OpenStreetMap
        </HtExternalLink>
        ·
        <HtExternalLink href="https://opendatacommons.org/licenses/odbl/">
          ODbL
        </HtExternalLink>
      </div>
    </template>
  </div>
</template>
