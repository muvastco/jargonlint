# zork comment
FROM alpine:3.19 AS zork_stage
ARG ZORK_ARG=1
ENV ZORK_OLD zork value
ENV ZORK_ENV="zork text"
LABEL zork_label="zork"
RUN echo "zork text"
