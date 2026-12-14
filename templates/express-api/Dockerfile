FROM node:22-slim AS build
WORKDIR /app
COPY . .
{% if package_manager == "yarn" %}RUN yarn install && yarn run build
{% else %}RUN npm install && npm run build
{% endif %}
FROM node:22-slim
ENV NODE_ENV=production HOST=0.0.0.0
WORKDIR /app
COPY --from=build /app/node_modules ./node_modules
COPY --from=build /app/dist ./dist
COPY package.json ./
USER node
EXPOSE 3000
CMD ["node", "dist/server.js"]
