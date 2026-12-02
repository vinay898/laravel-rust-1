export type Role = 'admin' | 'member';
export type Status = 'open' | 'in_progress' | 'closed';

export interface User {
    id: number;
    name: string;
    email: string;
    role: Role;
    created_at: string;
    reported_issues_count?: number;
    assigned_issues_count?: number;
}

export interface Assignee {
    id: number;
    name: string;
}

export interface Issue {
    id: number;
    title: string;
    description: string;
    status: Status;
    reporter_id: number;
    assignee_id: number | null;
    created_at: string;
    updated_at: string;
    reporter?: User;
    assignee?: User | null;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    links: PaginationLink[];
    total: number;
    from: number | null;
    to: number | null;
}

export interface SharedProps {
    name: string;
    auth: {
        user: User | null;
        can: { manageUsers: boolean };
    };
    [key: string]: unknown;
}

export const statusLabels: Record<Status, string> = {
    open: 'Open',
    in_progress: 'In progress',
    closed: 'Closed',
};
