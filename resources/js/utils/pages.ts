import type { IconDefinition } from '@fortawesome/fontawesome-svg-core';
import { faChartColumn, faHammer, faPlug, faRobot, faUserGear } from '@fortawesome/free-solid-svg-icons';

/** The pages that have an icon, by the name of their route. The navigation menu and the title of the page share it. */
export enum PageName {
    BotInfo = 'bot_info.show',
    Api = 'api_info.show',
    Analytics = 'analytics.show',
    Settings = 'settings.edit',
    Profile = 'profile.edit',
}

export const pageIcons: Record<PageName, IconDefinition> = {
    [PageName.BotInfo]: faRobot,
    [PageName.Api]: faPlug,
    [PageName.Analytics]: faChartColumn,
    [PageName.Settings]: faHammer,
    [PageName.Profile]: faUserGear,
};
