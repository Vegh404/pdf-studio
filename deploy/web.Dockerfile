FROM node:26-trixie-slim AS build
WORKDIR /src/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
RUN npm run build
COPY deploy/nginx/headers.mjs /src/deploy/nginx/
RUN node /src/deploy/nginx/headers.mjs > /src/headers.conf

FROM nginx:1.30-alpine
COPY deploy/nginx/nginx.conf /etc/nginx/nginx.conf
COPY --from=build /src/headers.conf /etc/nginx/headers.conf
COPY --from=build /src/frontend/dist /srv/web
USER nginx
ENTRYPOINT []
CMD ["nginx", "-g", "daemon off;"]
