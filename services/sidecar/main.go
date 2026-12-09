package main

import "fmt"

func greeting() string {
	return "Hello from sidecar!"
}

func main() {
	fmt.Println(greeting())
}
