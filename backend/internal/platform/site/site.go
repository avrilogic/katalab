// Package site tells the web app what this installation offers.
package site

import (
	"context"
	"errors"
	"io/fs"
	"os"
	"path/filepath"

	pb "katalab/gen/katalab/v1"
)

// Handler implements katalabv1connect.SiteServiceHandler.
type Handler struct{ Site *pb.GetSiteResponse }

// GetSite implements katalabv1connect.SiteServiceHandler.
func (h Handler) GetSite(context.Context, *pb.GetSiteRequest) (*pb.GetSiteResponse, error) {
	return h.Site, nil
}

// Legal reads imprint.md and privacy.md of dir; what is not there is empty.
func Legal(dir string) (imprint, privacy string, err error) {
	if dir == "" {
		return "", "", nil
	}
	read := func(name string) string {
		b, rerr := os.ReadFile(filepath.Join(dir, name))
		if rerr != nil && !errors.Is(rerr, fs.ErrNotExist) {
			err = errors.Join(err, rerr)
		}
		return string(b)
	}
	return read("imprint.md"), read("privacy.md"), err
}
