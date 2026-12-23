import {
  closestCenter,
  DndContext,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type Announcements,
} from '@dnd-kit/core';
import {
  rectSortingStrategy,
  SortableContext,
  sortableKeyboardCoordinates,
  useSortable,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { GripVertical } from 'lucide-react';
import type { ReactNode } from 'react';
import { useText } from '../lib/i18n';

interface AreaProps {
  ids: string[];
  onMove: (from: number, to: number) => void;
  children: ReactNode;
}

/** Daftar yang bisa diurutkan dengan mouse, sentuhan, atau keyboard. */
export function SortableArea({ ids, onMove, children }: AreaProps) {
  const t = useText();
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 4 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const position = (id: string | number) => ids.indexOf(String(id)) + 1;
  const announcements: Announcements = {
    onDragStart: ({ active }) => t.sortable.start(position(active.id)),
    onDragOver: ({ over }) => (over ? t.sortable.over(position(over.id)) : undefined),
    onDragEnd: ({ over }) => (over ? t.sortable.end(position(over.id)) : t.sortable.cancelled),
    onDragCancel: () => t.sortable.cancelled,
  };
  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      accessibility={{
        announcements,
        screenReaderInstructions: {
          draggable: t.sortable.instructions,
        },
      }}
      onDragEnd={({ active, over }) => {
        if (over && active.id !== over.id) onMove(position(active.id) - 1, position(over.id) - 1);
      }}
    >
      <SortableContext items={ids} strategy={rectSortingStrategy}>
        {children}
      </SortableContext>
    </DndContext>
  );
}

interface ItemProps {
  id: string;
  /** Nama untuk pembaca layar, misalnya "laporan.pdf". */
  label: string;
  disabled: boolean;
  className: string;
  children: (handle: ReactNode) => ReactNode;
}

export function SortableItem({ id, label, disabled, className, children }: ItemProps) {
  const t = useText();
  const {
    attributes,
    listeners,
    setNodeRef,
    setActivatorNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id, disabled });
  const handle = disabled ? null : (
    <button
      type="button"
      ref={setActivatorNodeRef}
      {...attributes}
      {...listeners}
      aria-label={t.sortable.drag(label)}
      className="grid size-11 shrink-0 cursor-grab touch-none place-items-center rounded-lg text-muted hover:text-ink active:cursor-grabbing"
    >
      <GripVertical size={18} aria-hidden />
    </button>
  );
  return (
    <li
      ref={setNodeRef}
      style={{ transform: CSS.Translate.toString(transform), transition }}
      className={`${className} ${isDragging ? 'relative z-10 bg-surface shadow-card' : ''}`}
    >
      {children(handle)}
    </li>
  );
}
