FROM golang:1.25 AS build
WORKDIR /src
COPY . .
RUN go mod tidy && CGO_ENABLED=0 go build -o /server .

FROM scratch
COPY --from=build /server /server
USER 65532:65532
ENV PORT=3000
EXPOSE 3000
ENTRYPOINT ["/server"]
