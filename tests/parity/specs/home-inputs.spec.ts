import { expect, test, VIEWPORTS } from '../support/pair';

const popups = [
    { name: 'datetime', input: 'datetimepicker-input', popup: 'datetime-picker-popup', separate: false },
    { name: 'timezone', input: 'timezonepicker-input', popup: 'timezone-picker-popup', separate: false },
    { name: 'date', input: 'datepicker-input', popup: 'date-picker-popup', separate: true },
    { name: 'time', input: 'timepicker-input', popup: 'time-picker-popup', separate: true },
];

for (const [size, viewport] of Object.entries(VIEWPORTS)) {
    test.describe(size, () => {
        test.use({ viewport });

        for (const { name, input, popup, separate } of popups) {
            test(`home, ${name} input pressed`, async ({ pair }) => {
                await pair.visit('/en');
                if (separate) {
                    await pair.both((page) => page.locator('#separate-inputs').evaluate((el: HTMLInputElement) => el.click()));
                    await pair.checkpoint('separate-inputs');
                }
                await pair.both(async (page) => {
                    await page.getByTestId(input).click();
                    await expect(page.getByTestId(popup)).toBeVisible();
                });
                await pair.checkpoint(`${name}-open`);
            });
        }
    });
}
