export interface BotCommandTranslation {
    id: string;
    commandId: string;
    optionId: string | null;
    choiceId: string | null;
    locale: string;
    field: string;
    value: string;
}

interface BotCommandTranslationKeyOptions {
    commandId: string;
    optionId?: string | null;
    choiceId?: string | null;
    field: string;
}

export const getBotCommandTranslationKey = ({
    commandId,
    optionId = null,
    choiceId = null,
    field,
}: BotCommandTranslationKeyOptions) => `${commandId}.${optionId}.${choiceId}.${field}`;
