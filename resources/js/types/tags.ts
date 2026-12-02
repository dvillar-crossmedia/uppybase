export const tagColors = ['slate', 'blue', 'cyan', 'indigo', 'pink', 'orange'] as const;

export type TagColor = (typeof tagColors)[number];

export interface Tag {
    id: string;
    name: string;
    color: TagColor;
}

/** A tag as the monitor form sends it; a name nobody used before creates the tag. */
export interface TagChoice {
    name: string;
    color: TagColor;
}
