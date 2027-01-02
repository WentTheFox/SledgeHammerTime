export enum MessageTimestampFormat {
    /** @example `18/08/2021` */
    SHORT_DATE = 'd',
    /** @example `18 August 2021 09:52` */
    SHORT_FULL = 'f',
    /** @example `09:52` */
    SHORT_TIME = 't',
    /** @example `18 August 2021` */
    LONG_DATE = 'D',
    /** @example `Wednesday, 18 August 2021 09:52` */
    LONG_FULL = 'F',
    /** @example `18/08/2021 09:52` */
    SHORT_COMPACT = 's',
    /** @example `18/08/2021 09:52:00` */
    LONG_COMPACT = 'S',
    /** @example `8 minutes ago` */
    RELATIVE = 'R',
    /** @example `09:52:00` */
    LONG_TIME = 'T',
}

export const validMessageTimestampFormats = new Set<MessageTimestampFormat>(
    Object.values(MessageTimestampFormat).sort((a, b) => a.localeCompare(b)),
);

export const isValidMessageTimestampFormat = (value: unknown): value is MessageTimestampFormat =>
    typeof value === 'string' && validMessageTimestampFormats.has(value as MessageTimestampFormat);
