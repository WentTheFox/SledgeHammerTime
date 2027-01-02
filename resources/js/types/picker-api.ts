import type { DialMode } from '@/utils/dial';

/** What the calendar exposes to the picker that holds it */
export interface DatePickerCalendarApi {
    setSelection: (year: number, month: number, date: number) => void;
}

/** What the dial exposes to the picker that holds it */
export interface TimePickerDialAPI {
    setMode: (mode: DialMode) => void;
}
