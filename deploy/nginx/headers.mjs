// Menulis header dari frontend/security.ts sebagai konfigurasi Nginx, supaya nilainya tidak ditulis dua kali.
import { securityHeaders } from '../../frontend/security.ts';

for (const [name, value] of Object.entries(securityHeaders)) {
  console.log(`add_header ${name} "${value}" always;`);
}
