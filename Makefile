.PHONY: up test build

up:
	python3 -m guest.vm prepare all
	docker compose up -d --wait

test: up
	python3 -m unittest discover -s tests/python
	docker compose exec -T app cargo test --locked
	python3 -m guest.vm check all

build:
	docker compose -f compose.yaml -f build/compose.yaml build firecracker
	python3 -m build.images all
