<script setup lang="ts">
import MinimalLayout from '@/Layouts/MinimalLayout.vue';
import AddAppLinks from '@/pages/AddApp/AddAppLinks.vue';
import { Head, usePage } from '@inertiajs/vue3';

// A public file, served as it is: a literal `src` in the template would be treated as a module to bundle
const logo = '/logos/logo.png';
const appName = usePage().props.name;
</script>

<template>
    <Head :title="$t('timestampPicker.usefulLinks.bot.header')" />
    <MinimalLayout>
        <div class="page">
            <img :src="logo" alt="" class="logo" />
            <h1 class="title">
                {{ appName }}
            </h1>
            <p class="subtitle">
                {{ $t('addApp.title') }}
            </p>
            <AddAppLinks />
        </div>
    </MinimalLayout>
</template>

<style lang="scss">
@use '../../../css/design';

.page {
    color: design.app-color('add-app-color');
    background-color: design.app-color('add-app-bg');
    padding: 1em;
    width: 100%;
    min-height: 100vh;
    display: flex;
    flex-flow: column;
    justify-content: center;
    align-items: center;
}

.logo {
    width: 80px;
    height: 80px;
    border-radius: 20px;
    background-color: #000;
    border: 1px solid design.app-color('add-app-logo-border');
}

.title {
    font-size: 1.375rem;
    margin: 0.5em 0;
}

.subtitle {
    font-size: 0.875rem;
    margin: 0 0 1em;
}

.title,
.subtitle {
    text-align: center;
}
</style>
