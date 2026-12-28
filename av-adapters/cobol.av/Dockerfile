FROM alpine:3.19
RUN apk add --no-cache gnucobol make
WORKDIR /app
COPY . .
RUN make
CMD ["./PrismCOBOL/prism_governance"]
