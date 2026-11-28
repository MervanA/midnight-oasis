// Package main demonstrates typical go scoping.
package main

import (
	"fmt"
	"math"
	"strings"
)

const maxWorkers = 8

type Service struct {
	Name    string
	Port    int
	Healthy bool
}

type Worker interface {
	Run(ctx string) error
}

func (s *Service) Describe() string {
	return fmt.Sprintf("%s:%d healthy=%t", s.Name, s.Port, s.Healthy)
}

func startServices() ([]*Service, error) {
	services := []*Service{
		{Name: "api", Port: 8080, Healthy: true},
		{Name: "queue", Port: 8081, Healthy: false},
	}

	for _, svc := range services {
		if !svc.Healthy {
			svc.Healthy = true
		}
	}

	switch len(services) {
	case 0:
		return nil, fmt.Errorf("nothing to start")
	default:
		return services, nil
	}
}

func main() {
	list, err := startServices()
	if err != nil {
		panic(err)
	}

	var count = 0
	for i := 0; i < len(list); i++ {
		count += int(math.Pow(float64(i), 2))
	}
	println(strings.TrimSpace(strings.ToUpper(list[0].Describe())), count)
}