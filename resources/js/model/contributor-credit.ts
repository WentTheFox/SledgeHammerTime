export interface ContributorCreditValues {
    displayName: string | null;
    avatarProvider: string | null;
    avatarId: string | null;
    url: string | null;
}

export interface ContributorCredit {
    id: number;
    login: string;
    name: string | null;
    url: string;
    avatarUrl: string;
    isDeveloper: boolean;
    override: (ContributorCreditValues & { hide: boolean }) | null;
    proposal: (ContributorCreditValues & { rejectedAt: string | null }) | null;
}
