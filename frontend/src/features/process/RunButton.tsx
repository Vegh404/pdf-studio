import type { ReactNode } from 'react';

interface Props {
  disabled: boolean;
  /** Tanpa ini, tombol mengirim formulir di sekitarnya. */
  onClick?: () => void;
  children: ReactNode;
}

export function RunButton({ disabled, onClick, children }: Props) {
  return (
    <button
      type={onClick ? 'button' : 'submit'}
      disabled={disabled}
      onClick={onClick}
      className="mt-6 w-full button-main disabled:cursor-not-allowed disabled:opacity-50 sm:w-auto"
    >
      {children}
    </button>
  );
}
