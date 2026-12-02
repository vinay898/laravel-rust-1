import { type Status, statusLabels } from '@/types';

const colors: Record<Status, string> = {
    open: 'bg-amber-100 text-amber-800',
    in_progress: 'bg-sky-100 text-sky-800',
    closed: 'bg-slate-200 text-slate-700',
};

export default function StatusBadge({ status }: { status: Status }) {
    return (
        <span className={`rounded-full px-2 py-0.5 text-xs font-medium ${colors[status]}`}>{statusLabels[status]}</span>
    );
}
