import type { ReactNode } from 'react';

interface Props {
  disabled: boolean;
  onClick: () => void;
  children: ReactNode;
}

export function RunButton({ disabled, onClick, children }: Props) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className="mt-6 w-full button-main disabled:cursor-not-allowed disabled:opacity-50 sm:w-auto"
    >
      {children}
    </button>
  );
}
