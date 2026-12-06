FROM node:22-alpine

WORKDIR /app
COPY package.json ./
COPY src ./src
COPY public ./public

ENV NODE_ENV=production
ENV PORT=8787
ENV DATA_DIR=/app/data
EXPOSE 8787
VOLUME ["/app/data"]

CMD ["node", "src/index.mjs"]
