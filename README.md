# Software Engineering: study guide

Independent companion to Ian Sommerville, *Software Engineering*, tenth edition, Pearson. This guide follows the [author’s 2015 tenth-edition release](https://software-engineering-book.com/) and [Pearson’s detailed contents](https://www.oreilly.com/library/view/software-engineering-10th/9780137586691/xhtml/fileP700049592600000000000000000C577.xhtml), not the 1982 first edition. The tenth edition also appears in later printings and electronic listings.

## Read and run

Run `python3 -m http.server 8000` from the repository root, then open [the searchable reader](http://localhost:8000/). This uses pinned browser dependencies for Markdown rendering, sanitization and highlighting. The direct Markdown links below do not need the reader.

[Run the paired Python and Rust lab](labs/README.md) with `sh labs/check.sh`. Start by writing a requirement that distinguishes an accepted action from a harmless retry. The model compares every intermediate response and state to an independently written oracle. Serial model agreement is not a production concurrency guarantee.

The explanations, diagrams, examples, and practice questions here are original. This project does not reproduce Pearson’s illustrations, case studies, or exercise solutions. Security material emphasizes defensive design and assurance.

## Chapters

- [1. Introduction](chapters/ch-01.md)
- [2. Software Processes](chapters/ch-02.md)
- [3. Agile Software Development](chapters/ch-03.md)
- [4. Requirements Engineering](chapters/ch-04.md)
- [5. System Modeling](chapters/ch-05.md)
- [6. Architectural Design](chapters/ch-06.md)
- [7. Design and Implementation](chapters/ch-07.md)
- [8. Software Testing](chapters/ch-08.md)
- [9. Software Evolution](chapters/ch-09.md)
- [10. Dependable Systems](chapters/ch-10.md)
- [11. Reliability Engineering](chapters/ch-11.md)
- [12. Safety Engineering](chapters/ch-12.md)
- [13. Security Engineering](chapters/ch-13.md)
- [14. Resilience Engineering](chapters/ch-14.md)
- [15. Software Reuse](chapters/ch-15.md)
- [16. Component-Based Software Engineering](chapters/ch-16.md)
- [17. Distributed Software Engineering](chapters/ch-17.md)
- [Chapter 18: Service-oriented software engineering](chapters/ch-18.md)
- [Chapter 19: Systems engineering](chapters/ch-19.md)
- [Chapter 20: Systems of systems](chapters/ch-20.md)
- [Chapter 21: Real-time software engineering](chapters/ch-21.md)
- [Chapter 22: Project management](chapters/ch-22.md)
- [Chapter 23: Project planning](chapters/ch-23.md)
- [Chapter 24: Quality management](chapters/ch-24.md)
- [Chapter 25: Configuration management](chapters/ch-25.md)
