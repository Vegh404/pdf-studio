import { useLanguage } from '..';
import { adminEn } from './en';
import { adminId, type AdminDictionary } from './id';

/** Terpisah dari kamus utama supaya pengunjung biasa tidak ikut mengunduhnya. */
export const useAdminText = (): AdminDictionary => (useLanguage() === 'id' ? adminId : adminEn);
