import type { IconDefinition } from '@fortawesome/fontawesome-svg-core';
import { faHammer, faUserGear } from '@fortawesome/free-solid-svg-icons';

/** The pages that have an icon, by the name of their route. The navigation menu and the title of the page share it. */
export enum PageName {
    Settings = 'settings.edit',
    Profile = 'profile.edit',
}

export const pageIcons: Record<PageName, IconDefinition> = {
    [PageName.Settings]: faHammer,
    [PageName.Profile]: faUserGear,
};
