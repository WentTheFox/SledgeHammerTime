<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { dateTimeLibraryInject, devModeInject, themeInject } from '@/injection-keys';
import { MessageTimestampFormat } from '@/model/message-timestamp-format';
import HtCard from '@/Reusable/HtCard.vue';
import { PageName } from '@/utils/pages';
import HtFormCheckboxModelled from '@/Reusable/HtFormCheckboxModelled.vue';
import { Trans, useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import {
    ArcElement,
    BarElement,
    CategoryScale,
    Chart as ChartJS,
    type ChartOptions,
    Legend,
    LinearScale,
    Title,
    Tooltip,
} from 'chart.js';
import { computed, inject, ref } from 'vue';
import { Bar, Doughnut } from 'vue-chartjs';

ChartJS.register(Title, Tooltip, Legend, BarElement, CategoryScale, LinearScale, ArcElement);

export interface DailyTotalItem {
    date: string;
    route: string | null;
    crawler: boolean;
    total: number;
}

export interface RouteBreakdownItem {
    route: string | null;
    crawler: boolean;
    total: number;
}

export interface LocaleBreakdownItem {
    locale: string | null;
    crawler: boolean;
    total: number;
}

export interface AnalyticsCardsProps {
    lastUpdated: string;
    windowDays: number;
    dailyTotals: Array<DailyTotalItem>;
    routeBreakdown: Array<RouteBreakdownItem>;
    localeBreakdown: Array<LocaleBreakdownItem>;
}

interface DataIndex {
    dailyTotals: Record<string, Record<string, DailyTotalItem>>;
    routes: Set<string | null>;
    dates: Set<string>;
}

const props = defineProps<AnalyticsCardsProps>();
const { t } = useTranslation();
const unknownLabel = computed(() => t('analytics.values.unknown'));
const TECHNICAL_ROUTES = new Set<string | null>(['status']);

const skipNull = ref(true);
const skipTechnicalRoutes = ref(true);
const skipCrawlers = ref(true);

const theme = inject(themeInject);
const devMode = inject(devModeInject);
const dtl = inject(dateTimeLibraryInject);
const lastUpdateTime = computed(() => (props.lastUpdated ? dtl?.value.fromIsoString(props.lastUpdated) : undefined));
// The visits were stored under these names, which are not the names of the routes
const ROUTE_PATHS: Record<string, string> = {
    home: '/',
    settings: '/settings',
    'profile.edit': '/profile',
    legal: '/legal',
    botInfo: '/app',
    api: '/api',
    addBot: '/add-bot',
    addBotNoLocale: '/add-bot',
    analytics: '/analytics',
    design: '/design',
    status: '/status',
};

const getRouteLabel = (r: string | null) => (r ? (ROUTE_PATHS[r] ?? r) : unknownLabel.value);
const getLocaleLabel = (l: string | null) => {
    if (!l) {
        return unknownLabel.value;
    }
    const tag = l.replace('_', '-');
    try {
        return `${new Intl.DisplayNames([tag], { type: 'language' }).of(tag) ?? l} (${l})`;
    } catch {
        return l;
    }
};

const isRowVisible = (r: { crawler: boolean }) => !(skipCrawlers.value && r.crawler);

/**
 * Rows come split by crawler flag, so the same key can appear twice - merge them into one total
 */
const mergeRows = <T extends { crawler: boolean; total: number }>(
    rows: T[],
    getKey: (row: T) => string | null,
): T[] => {
    const merged = rows.reduce((acc, row) => {
        if (isRowVisible(row)) {
            const key = getKey(row);
            const existing = acc.get(key);
            acc.set(key, existing ? { ...existing, total: existing.total + row.total } : { ...row });
        }
        return acc;
    }, new Map<string | null, T>());
    return [...merged.values()].sort((a, b) => b.total - a.total);
};

const dataIndex = computed(() =>
    props.dailyTotals.reduce(
        (acc, d) => {
            const skip = (skipTechnicalRoutes.value && TECHNICAL_ROUTES.has(d.route)) || !isRowVisible(d);
            if (!skip) {
                if (!(d.date in acc.dailyTotals)) {
                    acc.dailyTotals[d.date] = {};
                }
                const existing = acc.dailyTotals[d.date][String(d.route)];
                acc.dailyTotals[d.date][String(d.route)] = existing
                    ? { ...existing, total: existing.total + d.total }
                    : d;
                acc.routes.add(d.route);
                acc.dates.add(d.date);
            }
            return acc;
        },
        { dailyTotals: {}, dates: new Set(), routes: new Set() } as DataIndex,
    ),
);

const barChartData = computed(() => {
    const routes = [...dataIndex.value.routes];
    const dates = [...dataIndex.value.dates].sort();
    const palette = generatePalette(routes.length, theme?.isLightTheme ?? true);

    const datasets = routes.map((route, index) => {
        return {
            label: getRouteLabel(route),
            backgroundColor: palette[index],
            data: dates.map((date) => dataIndex.value.dailyTotals[date]?.[String(route)]?.total ?? 0),
            borderWidth: 0,
        };
    });

    return {
        labels: dates,
        datasets,
    };
});

/** The app's brand color, also used for the theme-color meta tag */
const BRAND_COLOR = '#5865F2';

/**
 * The first (usually most common) entry gets the brand color, the rest get darker along a smooth ramp
 * of blurple towards blue, so the less common an entry is, the further it is from the brand color.
 */
const generatePalette = (count: number, isLight: boolean) => {
    const colors: string[] = [];
    // The brand color is hsl(235, 86%, 65%); the end of the ramp is a dark blue
    const [endHue, endSaturation, endLightness] = isLight ? [228, 50, 30] : [226, 65, 30];

    for (let i = 0; i < count; i++) {
        if (i === 0) {
            colors.push(BRAND_COLOR);
            continue;
        }
        const progress = i / Math.max(count - 1, 1);
        const hue = 235 + (endHue - 235) * progress;
        const saturation = 86 + (endSaturation - 86) * progress;
        const lightness = 65 + (endLightness - 65) * progress;
        colors.push(`hsl(${Math.round(hue)}, ${Math.round(saturation)}%, ${Math.round(lightness)}%)`);
    }
    return colors;
};

const filteredRouteBreakdown = computed(() =>
    mergeRows(props.routeBreakdown, (r) => r.route).filter(
        (r) =>
            ((skipTechnicalRoutes.value && r.route !== null ? !TECHNICAL_ROUTES.has(r.route) : true) &&
                r.route !== null) ||
            !skipNull.value,
    ),
);

const routeChartData = computed(() => {
    return {
        labels: filteredRouteBreakdown.value.map((r) => getRouteLabel(r.route)),
        datasets: [
            {
                backgroundColor: generatePalette(props.routeBreakdown.length, theme?.isLightTheme ?? true),
                data: filteredRouteBreakdown.value.map((r) => r.total),
                borderWidth: 0,
            },
        ],
    };
});

const filteredLocaleBreakdown = computed(() =>
    mergeRows(props.localeBreakdown, (l) => l.locale).filter((l) => l.locale !== null || !skipNull.value),
);

const localeChartData = computed(() => ({
    labels: filteredLocaleBreakdown.value.map((l) => l.locale ?? unknownLabel.value),
    datasets: [
        {
            backgroundColor: generatePalette(props.localeBreakdown.length, theme?.isLightTheme ?? true),
            data: filteredLocaleBreakdown.value.map((l) => l.total),
            borderWidth: 0,
        },
    ],
}));

const labelsColor = computed(() => (theme?.isLightTheme ? '#333' : '#eee'));
const ticksColor = computed(() => (theme?.isLightTheme ? '#666' : '#ccc'));
const gridColor = computed(() => (theme?.isLightTheme ? 'rgba(0, 0, 0, 0.1)' : 'rgba(255, 255, 255, 0.1)'));

const barChartOptions = computed<ChartOptions<'bar'>>(() => ({
    responsive: true,
    maintainAspectRatio: false,
    resizeDelay: 50,
    skipNull: skipNull.value,
    scales: {
        y: {
            stacked: true,
            ticks: {
                color: ticksColor.value,
            },
            grid: {
                color: gridColor.value,
            },
        },
        x: {
            stacked: true,
            ticks: {
                color: ticksColor.value,
            },
            grid: {
                display: false,
            },
        },
    },
    plugins: {
        legend: {
            display: true,
            labels: {
                color: labelsColor.value,
            },
        },
        tooltip: {
            mode: 'index',
            callbacks: {
                title: (tooltipItems: { label: string }[]) => {
                    const title = tooltipItems[0].label;
                    const dateTotals = Object.values(dataIndex.value.dailyTotals[title] ?? {});
                    if (!dateTotals || dateTotals.length === 0) {
                        return title;
                    }

                    let total = dateTotals.reduce((sum, d) => sum + d.total, 0);
                    return `${title} (${total})`;
                },
            },
        },
    },
}));

const byRouteChartOptions = computed<ChartOptions<'doughnut'>>(() => ({
    responsive: true,
    maintainAspectRatio: false,
    resizeDelay: 50,
    plugins: {
        legend: {
            labels: {
                color: labelsColor.value,
            },
        },
    },
}));
const byLocaleChartOptions = computed<ChartOptions<'doughnut'>>(() => ({
    ...byRouteChartOptions.value,
    plugins: {
        ...byRouteChartOptions.value.plugins,
        tooltip: {
            callbacks: {
                title: (tooltipItems: { label: string }[]) => getLocaleLabel(tooltipItems[0].label),
            },
        },
    },
}));
</script>

<template>
    <HtCard>
        <template #header>
            <h1>
                <PageIcon :page="PageName.Analytics" class="me-1" />
                {{ $t('analytics.heading') }}
            </h1>
        </template>
        <p class="mb-2">
            {{ $t('analytics.description', { count: windowDays }) }}
        </p>
        <p class="mb-2">
            {{ $t('analytics.collectionMethod') }}
        </p>
        <p v-if="lastUpdateTime" class="mb-2">
            <Trans i18n-key="analytics.lastUpdated">
                <template #t1>
                    <TimestampPreview :ts="lastUpdateTime" :format="MessageTimestampFormat.RELATIVE" />
                </template>
            </Trans>
        </p>
        <HtFormCheckboxModelled
            v-if="devMode"
            id="skip-null"
            v-model="skipNull"
            label="Hide unknown values"
            class="mb-2"
        />
        <HtFormCheckboxModelled
            v-if="devMode"
            id="skip-technical-routes"
            v-model="skipTechnicalRoutes"
            label="Skip technical routes"
            class="mb-2"
        />
        <HtFormCheckboxModelled
            v-if="devMode"
            id="skip-crawlers"
            v-model="skipCrawlers"
            label="Hide crawlers"
            class="mb-2"
        />
    </HtCard>

    <HtCard class="analytics-card">
        <template #header>
            <h2>{{ $t('analytics.charts.dailyTotal') }}</h2>
        </template>
        <div class="analytics-chart-container analytics-chart-container-bar">
            <Bar :data="barChartData" :options="barChartOptions" />
        </div>
    </HtCard>

    <HtCard class="analytics-card">
        <template #header>
            <h2>{{ $t('analytics.charts.breakdown') }}</h2>
        </template>
        <div class="analytics-card-split">
            <div class="analytics-card-split-item">
                <h3>{{ $t('analytics.charts.byPage') }}</h3>
                <div class="analytics-chart-container analytics-chart-container-donut">
                    <Doughnut :data="routeChartData" :options="byRouteChartOptions" />
                </div>
            </div>
            <div class="analytics-card-split-item">
                <h3>{{ $t('analytics.charts.byLanguage') }}</h3>
                <div class="analytics-chart-container analytics-chart-container-donut">
                    <Doughnut :data="localeChartData" :options="byLocaleChartOptions" />
                </div>
            </div>
        </div>
    </HtCard>
</template>
