/**
 * The only exemptions from the pixel comparison. Each one needs a reason why the region can differ between two correct
 * renders; a difference between the apps is a finding, not a reason.
 */
export const masks: { selector: string; reason: string }[] = [
    { selector: '.build-info', reason: 'Commit hash and date of each image’s own build' },
];
