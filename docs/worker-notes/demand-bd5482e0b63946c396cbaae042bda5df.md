I will inspect the existing Python number dispatch, generator, and coverage against the number forms catalog.
I will preserve existing plain float behavior and implement only missing forms or fixes.
I will run focused Python, generator, and lint checks; the factory runs the full gate.
The base already has number forms; I found missing dispatch type hints and weak example/coverage checks. I added regression tests before fixing the dispatch and generator.
